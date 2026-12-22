//! Host da interface: a janela do aylis (o form `frmMain`, o que o usuário vê)
//! e uma janela Win32 OCULTA que fica com o que precisa de um HWND fixo e do
//! laço de mensagens:
//!
//! * `WM_APP_WAKE` — a fila de trabalho da main ([`crate::mainthread`]);
//! * `WM_TIMER` dos timers do bridge (os atalhos globais são `GlobalHotkey` do Aylis);
//! * a classe `TNoOBS`, que instaladores antigos procuram — um `WM_CLOSE` nela fecha o app.
//!
//! A instância única, os monitores, os aparelhos e o fim da sessão do Windows são do Aylis
//! (a trava no começo do [`run`], o `scrSystem` e o `appEvents` do frmMain).
//!
//! O laço é o do aylis (winit). Ele despacha as mensagens de TODAS as janelas
//! da thread, então a janela oculta funciona sem laço próprio. Ordem de
//! arranque/encerramento igual à de antes: COM → janelas → laço →
//! `on_shutdown` (com o STA ainda vivo) → `CoUninitialize`.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
use std::sync::atomic::AtomicIsize;
#[cfg(windows)]
use windows::core::{HSTRING, PCWSTR};
#[cfg(windows)]
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
#[cfg(windows)]
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
#[cfg(windows)]
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
#[cfg(windows)]
use windows::Win32::UI::Input::{RegisterRawInputDevices, RAWINPUTDEVICE, RIDEV_REMOVE};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::*;

use aylis::prelude::{ComponentId, Ui, WindowCommand};

use crate::app_view::{self, with_ui};
#[cfg(windows)]
use crate::single_instance::CLASS_NAME;
use crate::single_instance::LOCK_NAME;
#[cfg(windows)]
use crate::win;
use crate::{config, log, mainthread, startup_check, tray};

/// A janela oculta (mensagens, timers, atalhos, bandeja).
#[cfg(windows)]
static HOST_HWND: AtomicIsize = AtomicIsize::new(0);
/// HWND da janela do aylis, pra perguntas de qualquer thread (visível,
/// minimizada). 0 até a 1ª exibição.
#[cfg(windows)]
static VISIBLE_HWND: AtomicIsize = AtomicIsize::new(0);
/// Fora do Windows, o estado da janela que o próprio `ui` pediu (de qualquer thread): a
/// janela do sistema já nasceu, está à vista, está minimizada.
#[cfg(not(windows))]
static WINDOW_CREATED: AtomicBool = AtomicBool::new(false);
#[cfg(not(windows))]
static WINDOW_VISIBLE: AtomicBool = AtomicBool::new(false);
#[cfg(not(windows))]
static WINDOW_MINIMIZED: AtomicBool = AtomicBool::new(false);
/// "Fechar" de verdade (menu da bandeja, instalador): o fechar da janela não
/// esconde.
static REAL_QUIT: AtomicBool = AtomicBool::new(false);

/// Estado de janela que só a main thread toca.
#[derive(Default)]
struct WinState {
    /// Estava maximizada antes de ir pra bandeja: volta igual.
    was_maximized: bool,
    /// A janela ainda não apareceu nenhuma vez.
    never_shown: bool,
    /// O HWND do aylis já foi visto (o registro das janelas e o raw input do teclado).
    #[cfg(windows)]
    hwnd_seen: bool,
    /// /autostart sem bandeja: a 1ª exibição é minimizada.
    start_minimized: bool,
    /// Um `restore_from_tray` chegou antes de a janela existir: o `on_window_created`
    /// termina a exibição.
    show_pending: bool,
    /// O selo de "gravando" no botão da taskbar (o `Taskbar` do frmMain).
    recording_now: bool,
    fullscreen: bool,
}

thread_local! {
    static WSTATE: RefCell<WinState> = RefCell::new(WinState::default());
}

fn wstate<R>(f: impl FnOnce(&mut WinState) -> R) -> R {
    WSTATE.with(|s| f(&mut s.borrow_mut()))
}

/// Callbacks que o orquestrador (bridge) registra.
#[derive(Default)]
pub struct Hooks {
    pub on_timer: Option<fn(usize)>,
    pub on_should_hide_on_close: Option<fn() -> bool>,
    pub on_window_restored: Option<fn()>,
    /// A janela foi para a bandeja (o ócio que hiberna começa a contar).
    pub on_window_hidden: Option<fn()>,
    /// Janela criada, antes do laço: o backend e a interface sobem.
    pub on_start: Option<fn()>,
    pub on_shutdown: Option<fn()>,
}

static HOOKS: std::sync::Mutex<Hooks> = std::sync::Mutex::new(Hooks {
    on_timer: None,
    on_should_hide_on_close: None,
    on_window_restored: None,
    on_window_hidden: None,
    on_start: None,
    on_shutdown: None,
});

pub fn set_hooks(h: Hooks) {
    *HOOKS.lock().unwrap_or_else(|p| p.into_inner()) = h;
}

/// Lê os hooks SOB a trava e devolve só o ponteiro: o handler roda FORA dela.
/// Chamar o handler dentro travaria (deadlock) assim que ele chamasse algo do
/// `ui` que também lê um hook. O `Mutex` não é reentrante.
fn hooks<R>(f: impl FnOnce(&Hooks) -> R) -> R {
    f(&HOOKS.lock().unwrap_or_else(|p| p.into_inner()))
}

/// Solta os objetos COM guardados em `thread_local` da main. Tem que rodar ANTES
/// do `CoUninitialize`: o destrutor do `thread_local` só roda no ExitProcess,
/// com a DLL deles (explorerframe, do `ITaskbarList3`) já descarregada — a
/// saída caía.
pub fn release_thread_com() {}

/// Um pedido à janela do aylis (esconder, mostrar, minimizar...).
fn window_command(command: WindowCommand) {
    with_ui(move |ui| {
        if let Some(form) = app_view::main_form() {
            ui.window_command(form, command);
        }
    });
}

#[cfg(windows)]
fn host_window() -> HWND {
    HWND(HOST_HWND.load(Ordering::SeqCst) as *mut _)
}

/// HWND da janela visível (o form do aylis), se ela já foi criada pelo winit
/// (o laço começou). Antes disso, `None`.
#[cfg(windows)]
fn visible_hwnd() -> Option<HWND> {
    let form = app_view::main_form()?;
    aylis::platform::win::hwnd(form).map(|h| HWND(h as *mut _))
}

/// A janela do sistema já existe (o winit só a cria dentro do laço).
fn window_created() -> bool {
    #[cfg(windows)]
    return visible_hwnd().is_some();
    #[cfg(not(windows))]
    return WINDOW_CREATED.load(Ordering::SeqCst);
}

/// O que o `ui` pediu à janela, para as perguntas de qualquer thread (fora do Windows não
/// há HWND para perguntar ao sistema).
#[cfg(not(windows))]
fn note_window(visible: bool, minimized: bool) {
    WINDOW_VISIBLE.store(visible, Ordering::SeqCst);
    WINDOW_MINIMIZED.store(minimized, Ordering::SeqCst);
}

// ---------------------------------------------------------------------------
// API pública usada pelo bridge
// ---------------------------------------------------------------------------

/// Abre a URL no navegador padrão, ou a pasta no Explorer, pelo `AppLink` do Aylis (o
/// chamador já filtrou o esquema). Roda na thread da tela.
pub fn shell_open(url: &str) {
    // Teste: não abre navegador/Explorer de verdade.
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("shell_open:{url}"));
        return;
    }
    #[allow(unreachable_code)]
    {
        let url = url.to_owned();
        with_ui(move |ui| {
            if let Err(e) = aylis::prelude::AppLink::open_url(ui, &url) {
                log!("Abrir: {e}");
            }
        });
    }
}

/// Abre o Explorer na pasta de `path`, com o arquivo selecionado ("Abrir local do arquivo").
/// Pelo `explorer.exe /select,`: com o NoOBS como administrador, o Explorer abre na sessão
/// do usuário mesmo assim (ele entrega a janela à instância que já está rodando).
pub fn reveal_in_explorer(path: &str) {
    #[cfg(windows)]
    let path = path.replace('/', "\\");
    #[cfg(not(windows))]
    let path = path.to_owned();
    if !std::path::Path::new(&path).is_file() {
        crate::log!("Explorer: {path} nao existe mais.");
        return;
    }
    // Teste: não abre o Explorer de verdade.
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("reveal:{path}"));
        return;
    }
    #[cfg(windows)]
    #[allow(unreachable_code)]
    {
        use std::os::windows::process::CommandExt;
        // O caminho entre aspas: o `/select,` não aceita o escape do Rust (raw_arg).
        if let Err(e) = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{path}\"")).spawn() {
            crate::log!("Explorer: nao abriu ({e}).");
        }
    }
    // Fora do Windows, o "mostrar na pasta" do Aylis (o `FileManager1`; sem ele, a pasta).
    #[cfg(not(windows))]
    #[allow(unreachable_code)]
    {
        with_ui(move |ui| {
            if let Err(e) = aylis::prelude::AppLink::reveal(ui, &path) {
                crate::log!("Mostrar na pasta: {e}");
            }
        });
    }
}

/// Tira o registro de raw input do teclado que o winit (por baixo do Aylis) faz ao criar
/// o laço de eventos. Com ele, o Windows não chama o hook de teclado de baixo nível DESTE
/// processo enquanto a janela dele está em primeiro plano: com o NoOBS à frente, a Print
/// Screen do atalho (o `swallow` do `GlobalHotkey`, um hook assim) ia direto para a
/// Ferramenta de Captura e o print do NoOBS não saía. O Aylis não usa os eventos de teclado
/// raw (o teclado chega pelas mensagens da janela); o do mouse fica. Main thread, depois de
/// a janela existir.
#[cfg(windows)]
fn release_raw_keyboard() {
    let device = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x06, dwFlags: RIDEV_REMOVE, hwndTarget: HWND::default() };
    let ok = unsafe { RegisterRawInputDevices(&[device], std::mem::size_of::<RAWINPUTDEVICE>() as u32) };
    if let Err(e) = ok {
        log!("UI: o raw input do teclado nao saiu ({e}); com o NoOBS em primeiro plano a Print Screen fica com o Windows.");
    }
}

/// Só com a feature `app-tests` (executável de teste, fora do app): uma janela
/// ESCONDIDA, criada pelo teste, faz o papel da oculta — os `set_timer` do
/// Bridge disparam nela e as workers acordam a fila da main.
#[cfg(all(windows, feature = "app-tests"))]
pub fn attach_headless_window(hwnd: HWND) {
    HOST_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
    mainthread::set_wake_window(hwnd);
}

/// Só com `app-tests`: o `WM_TIMER` da janela do teste vai pro mesmo gancho.
#[cfg(feature = "app-tests")]
pub fn dispatch_timer(id: usize) {
    if let Some(f) = hooks(|h| h.on_timer) {
        f(id);
    }
}

/// `SetTimer` na janela oculta (`WM_TIMER` → hook `on_timer`). Mesmo id
/// reaproveitado substitui o timer anterior — por isso os ids são únicos.
#[cfg(windows)]
pub fn set_timer(id: usize, interval_ms: u32) {
    let hwnd = host_window();
    if !hwnd.0.is_null() {
        unsafe {
            SetTimer(Some(hwnd), id, interval_ms, None);
        }
    }
}

#[cfg(windows)]
pub fn kill_timer(id: usize) {
    let hwnd = host_window();
    if !hwnd.0.is_null() {
        unsafe {
            let _ = KillTimer(Some(hwnd), id);
        }
    }
}

// Fora do Windows, os timers do bridge são `set_timeout` do Aylis que se reagendam (como o
// `SetTimer`: repetem até o `kill_timer`, e o mesmo id substitui o anterior). Cada id guarda
// a geração de agora: um disparo de geração velha (timer trocado ou morto) não faz nada.
#[cfg(not(windows))]
thread_local! {
    static TIMERS: RefCell<std::collections::HashMap<usize, (u64, u64)>> = RefCell::new(std::collections::HashMap::new());
    static TIMER_GEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(not(windows))]
pub fn set_timer(id: usize, interval_ms: u32) {
    let generation = TIMER_GEN.with(|g| {
        g.set(g.get() + 1);
        g.get()
    });
    let ms = u64::from(interval_ms.max(1));
    with_ui(move |ui| {
        if let Some((_, old)) = TIMERS.with(|t| t.borrow_mut().insert(id, (generation, 0))) {
            if old != 0 {
                ui.clear_timeout(old);
            }
        }
        schedule_timer(ui, id, generation, ms);
    });
}

#[cfg(not(windows))]
fn schedule_timer(ui: &mut Ui, id: usize, generation: u64, ms: u64) {
    let handle = ui.set_timeout(ms, move |ui| {
        if TIMERS.with(|t| t.borrow().get(&id).map(|e| e.0)) != Some(generation) {
            return;
        }
        // O próximo antes do disparo: o handler pode matar ou trocar este timer.
        schedule_timer(ui, id, generation, ms);
        if let Some(f) = hooks(|h| h.on_timer) {
            f(id);
        }
    });
    TIMERS.with(|t| {
        if let Some(e) = t.borrow_mut().get_mut(&id) {
            if e.0 == generation {
                e.1 = handle;
            }
        }
    });
}

#[cfg(not(windows))]
pub fn kill_timer(id: usize) {
    with_ui(move |ui| {
        if let Some((_, handle)) = TIMERS.with(|t| t.borrow_mut().remove(&id)) {
            if handle != 0 {
                ui.clear_timeout(handle);
            }
        }
    });
}

/// Título configurável (`windowTitle`); vazio vira `NoOBS`. Usado na janela e
/// no tooltip da bandeja.
pub fn window_title() -> String {
    let t = config::get_config_str("windowTitle", "NoOBS");
    let t = t.trim();
    if t.is_empty() { "NoOBS".into() } else { t.to_owned() }
}

/// Aplica o título ao vivo (barra de título + tooltip da bandeja).
pub fn apply_window_title() {
    let title = window_title();
    let caption = title.clone();
    with_ui(move |ui| {
        if let Some(frm) = crate::generated::FrmMain::components(ui) {
            frm.form.set_caption(ui, caption.as_str());
        }
    });
    tray::update_tooltip(&title);
}

/// Janela visível, minimizada ou não. MINIMIZADA conta como visível (o botão
/// está na taskbar) — ao contrário de [`is_window_shown`]. De qualquer thread:
/// lê o HWND (a thread das prévias pergunta), não o estado do aylis.
#[cfg(windows)]
pub fn is_window_visible() -> bool {
    let h = VISIBLE_HWND.load(Ordering::SeqCst);
    h != 0 && unsafe { IsWindowVisible(HWND(h as *mut _)).as_bool() }
}

#[cfg(windows)]
pub fn is_window_shown() -> bool {
    let h = VISIBLE_HWND.load(Ordering::SeqCst);
    h != 0 && unsafe { IsWindowVisible(HWND(h as *mut _)).as_bool() && !IsIconic(HWND(h as *mut _)).as_bool() }
}

#[cfg(not(windows))]
pub fn is_window_visible() -> bool {
    WINDOW_CREATED.load(Ordering::SeqCst) && WINDOW_VISIBLE.load(Ordering::SeqCst)
}

#[cfg(not(windows))]
pub fn is_window_shown() -> bool {
    is_window_visible() && !WINDOW_MINIMIZED.load(Ordering::SeqCst)
}

/// Esconde a janela pra bandeja (instala o ícone se faltar).
pub fn hide_to_tray() {
    if !is_window_visible() {
        return;
    }
    // Sem ícone na bandeja, esconder deixaria o app sem como voltar (sem
    // janela, sem ícone — parece fechado): vai pra barra de tarefas.
    if !tray::install(&window_title()) {
        log::log("UI: bandeja indisponivel — minimizando pra barra de tarefas em vez de esconder.");
        minimize_to_taskbar();
        return;
    }
    crate::view::call(|v| v.window_hidden());
    let asked = std::time::Instant::now();
    with_ui(move |ui| {
        log::log(&format!("UI: janela escondida ({} ms depois do pedido).", asked.elapsed().as_millis()));
        if let Some(form) = app_view::main_form() {
            remember_maximized(ui, form);
            ui.window_command(form, WindowCommand::Hide);
        }
    });
    #[cfg(not(windows))]
    note_window(false, false);
    if let Some(f) = hooks(|h| h.on_window_hidden) {
        f();
    }
}

/// Devolve ao Windows as páginas do processo que não estão em uso (o working set encolhe;
/// o que for tocado de novo volta sozinho).
pub fn trim_memory() {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Threading::SetProcessWorkingSetSize(windows::Win32::System::Threading::GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// A dica do ícone da bandeja diz que o app está hibernando.
pub fn set_tray_hibernating(on: bool) {
    let title = window_title();
    let tip = if on { crate::lang::tr_with("{{title}} (hibernando)", &[("title", &title)]) } else { title };
    tray::update_tooltip(&tip);
}

/// A janela estava maximizada (o Aylis sabe): volta igual da bandeja ou da taskbar.
fn remember_maximized(ui: &Ui, form: ComponentId) {
    let max = ui.is_maximized(form);
    wstate(|s| s.was_maximized = max);
}

/// Minimiza pra TASKBAR (sem bandeja) — `minimizeOnRecord` com `closeToTray`
/// desligado.
pub fn minimize_to_taskbar() {
    if !is_window_visible() {
        return;
    }
    crate::view::call(|v| v.window_hidden());
    with_ui(|ui| {
        if let Some(form) = app_view::main_form() {
            remember_maximized(ui, form);
            ui.window_command(form, WindowCommand::Minimize);
        }
    });
    #[cfg(not(windows))]
    note_window(true, true);
}

/// Ícone na bandeja SEM esconder a janela (ativar `closeToTray`).
pub fn ensure_tray_icon() {
    tray::install(&window_title());
}

pub fn remove_tray_icon() {
    tray::remove();
}

/// Mostra a janela (1ª vez, ou voltando da bandeja/taskbar) no estado em que
/// estava. Idempotente.
pub fn restore_from_tray() {
    // O winit só cria o HWND dentro do laço de eventos: posição, tamanho,
    // maximizar e foco vão quando ele existir (Win32 direto).
    with_ui(finish_show);
    if !config::get_config_bool("closeToTray", true) {
        tray::remove();
    }
    if let Some(f) = hooks(|h| h.on_window_restored) {
        f();
    }
}

/// A janela do sistema nasceu (`on_window_created` do frmMain): a exibição que esperava
/// por ela termina aqui; sem nenhuma, só o ícone.
pub fn on_window_created(ui: &mut Ui) {
    #[cfg(not(windows))]
    WINDOW_CREATED.store(true, Ordering::SeqCst);
    // Fora do Windows a lista dos monitores é a do Aylis, copiada para as workers.
    #[cfg(not(windows))]
    {
        crate::win_preview::update(ui.monitors());
        // A primeira lista dos aparelhos saiu antes dela: refaz com os monitores.
        crate::bridge::on_display_change();
    }
    // O que foi postado antes do laço começar (o `restore_from_tray` do início) fica na fila
    // do Aylis sem acordar a tela: roda agora, com a janela já criada.
    ui.process_posted();
    if wstate(|s| std::mem::take(&mut s.show_pending)) {
        finish_show(ui);
    } else {
        on_visible_hwnd();
    }
}

/// Segunda metade do [`restore_from_tray`], com o HWND já criado. O winit cria
/// a janela num evento do laço que pode vir depois: aí fica pendente e o
/// [`on_window_created`] termina.
///
/// Tudo pelos comandos do Aylis (nada direto na janela pelo Windows): o `Show` mostra, tira
/// do minimizado e traz para a frente (o `force_foreground` do frmMain); o tamanho e o lugar
/// da primeira vez são os do form (centralizado).
fn finish_show(ui: &mut Ui) {
    let Some(form) = app_view::main_form() else { return };
    if !window_created() {
        wstate(|s| s.show_pending = true);
        // No Wayland a janela escondida não existe até o `Show` (o Aylis a cria nele): sem
        // pedir, o `on_window_created` que termina a exibição nunca vinha.
        #[cfg(not(windows))]
        ui.window_command(form, WindowCommand::Show);
        return;
    }
    on_visible_hwnd();
    log::log("UI: mostrando a janela (pedido do NoOBS).");
    if wstate(|s| std::mem::take(&mut s.never_shown)) {
        log::log("UI: janela mostrada pela primeira vez.");
    }
    // /autostart sem bandeja: minimizado na taskbar, sem roubar o foco.
    if wstate(|s| std::mem::take(&mut s.start_minimized)) {
        ui.window_command(form, WindowCommand::Minimize);
        #[cfg(not(windows))]
        note_window(true, true);
        return;
    }
    ui.window_command(form, WindowCommand::Show);
    if wstate(|s| s.was_maximized) {
        ui.window_command(form, WindowCommand::Maximize);
    }
    #[cfg(not(windows))]
    note_window(true, false);
}

/// Anti-roubo de foco: clicando numa notificação, o processo em primeiro plano
/// é o shell e o Windows recusa o `SetForegroundWindow` (a janela aparece
/// atrás, com o botão piscando). Compartilhar o input com a thread em primeiro
/// plano por um instante libera. O mesmo na seleção do print: a Print Screen é engolida pelo
/// hook, o NoOBS não recebeu a última tecla e o Windows recusa (sem o foco, o Esc ia para o
/// app de trás).
#[cfg(windows)]
pub fn bring_to_front(hwnd: HWND) {
    unsafe {
        let fg = GetForegroundWindow();
        let me = GetCurrentThreadId();
        let mut attached = None;
        if !fg.0.is_null() && fg != hwnd {
            let fg_thread = GetWindowThreadProcessId(fg, None);
            if fg_thread != 0 && fg_thread != me && AttachThreadInput(me, fg_thread, true).as_bool() {
                attached = Some(fg_thread);
            }
        }
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        if let Some(t) = attached {
            let _ = AttachThreadInput(me, t, false);
        }
    }
}

/// O HWND do aylis só existe depois que o laço começa: o ícone do exe entra aqui (a
/// barra de título escura vem do Aylis, pelo `dark` do tema).
#[cfg(not(windows))]
fn on_visible_hwnd() {}

#[cfg(windows)]
fn on_visible_hwnd() {
    let Some(hwnd) = visible_hwnd() else { return };
    VISIBLE_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
    crate::window_watch::start(hwnd.0 as isize);
    if !wstate(|s| std::mem::replace(&mut s.hwnd_seen, true)) {
        // Sem isso, a Print Screen dos atalhos não chega ao hook com o NoOBS à frente.
        release_raw_keyboard();
    }
}

/// Selo de "gravando" no botão da taskbar: o `Taskbar` do frmMain (o Aylis aplica no botão
/// e põe de novo quando a janela reaparece).
pub fn set_window_icon_recording(on: bool) {
    if wstate(|s| std::mem::replace(&mut s.recording_now, on) == on) {
        return;
    }
    with_ui(move |ui| {
        if let Some(frm) = crate::generated::FrmMain::components(ui) {
            frm.tbrMain.set_badge(ui, if on { "•" } else { "" });
        }
    });
}

/// Popup do menu da bandeja no tema do app (o bridge resolve `system` antes).
pub fn apply_tray_menu_theme(dark: bool) {
    tray::set_menu_theme(dark);
}

/// Tela cheia da janela: sem bordas, cobrindo o monitor onde ela está.
///
/// Sem bordas, no monitor da janela (o `SetFullscreen` do aylis).
pub fn toggle_fullscreen() {
    let on = wstate(|s| {
        s.fullscreen = !s.fullscreen;
        s.fullscreen
    });
    window_command(WindowCommand::SetFullscreen(on));
}

/// Fecha o app de verdade (menu da bandeja, instalador).
pub fn quit() {
    REAL_QUIT.store(true, Ordering::SeqCst);
    with_ui(|ui| ui.request_close());
}

/// [X] / Alt+F4 na janela (o `on_close_query` do `frmMain`): vai pra bandeja
/// (closeToTray, gravando, buffer) em vez de fechar — a decisão é do bridge.
pub fn on_close_query(ui: &mut Ui) {
    if !REAL_QUIT.load(Ordering::SeqCst) && hooks(|h| h.on_should_hide_on_close).is_some_and(|f| f()) {
        log::log("UI: fechar a janela — vai pra bandeja.");
        ui.cancel_close();
        hide_to_tray();
        return;
    }
    log::log("UI: fechar a janela — fechando o app (bandeja desligada).");
    REAL_QUIT.store(true, Ordering::SeqCst);
}

/// Comandos do menu da bandeja que são do `ui` (Abrir / Fechar).
fn on_tray_command(id: i32) {
    match id {
        tray::ID_TRAY_SHOW => restore_from_tray(),
        tray::ID_TRAY_QUIT => {
            log::log("UI: Sair pelo menu da bandeja — fechando o app.");
            quit();
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Janela oculta
// ---------------------------------------------------------------------------

#[cfg(windows)]
extern "system" fn host_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        mainthread::WM_APP_WAKE => {
            mainthread::drain();
            LRESULT(0)
        }
        WM_TIMER => {
            if let Some(f) = hooks(|h| h.on_timer) {
                f(wparam.0);
            }
            LRESULT(0)
        }
        // Ninguém vê esta janela: um WM_CLOSE nela é o instalador pedindo pro
        // app fechar com educação.
        WM_CLOSE => {
            log::log("UI: WM_CLOSE na janela oculta — fechando o app.");
            quit();
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(windows)]
fn create_host_window(hinst: HINSTANCE) -> Option<HWND> {
    unsafe {
        let class_name = HSTRING::from(CLASS_NAME);
        let wc = WNDCLASSW {
            lpfnWndProc: Some(host_proc),
            hInstance: hinst,
            hIcon: win::main_icon(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);
        // Janela de topo NUNCA mostrada — não `HWND_MESSAGE`: janela só de
        // mensagens não recebe broadcast (`WM_DISPLAYCHANGE`, `TaskbarCreated`)
        // e o `FindWindow` da 2ª instância e do instalador não a acha.
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            &class_name,
            &HSTRING::from(window_title()),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst),
            None,
        )
        .ok()
    }
}

/// Posição e tamanho iniciais: 1700×1200, limitado a 90% da área de trabalho e
/// centralizado nela (pixels físicos: o processo é DPI-aware).
/// Entry point do app.
pub fn run() {
    if let Ok(dir) = std::env::current_exe().map(|p| p.parent().map(|d| d.to_path_buf())) {
        if let Some(dir) = dir {
            let _ = std::env::set_current_dir(dir);
        }
    }
    let cmd = crate::win::cmdline_lower();
    log!("OBSUI.Run: cmdline=\"{cmd}\"");
    let autostart = cmd.contains("/autostart") || cmd.contains("/tray");
    let close_to_tray = config::get_config_bool("closeToTray", true);
    // /autostart: closeToTray ligado = bandeja; desligado = minimizado na
    // taskbar. Nenhum caso de autostart faz a janela "pular" no logon.
    let start_in_tray = autostart && close_to_tray;
    let start_minimized = autostart && !close_to_tray;

    // Instância única, do Aylis: a 2ª abertura entrega os argumentos à 1ª (o
    // `app_second_instance` do frmMain decide se mostra a janela) e sai. Também com a 1ª
    // aberta como administrador. A trava tem o nome de sempre: uma versão antiga aberta
    // também barra esta.
    if !aylis::platform::claim_single_instance_with(
        aylis::core::SingleInstance::User,
        "noobs",
        LOCK_NAME,
        aylis::core::SecondInstance::Forward,
    ) {
        log::log("OBSUI.Run: o NoOBS já está aberto; esta abertura sai.");
        return;
    }
    // O nome da entrada do início com o Windows (o mesmo do instalador do Aylis).
    aylis::platform::set_app_identity("noobs", "NoOBS");
    // Desligar, reiniciar ou sair da conta: o arquivo em gravação fecha de dentro do
    // `WM_ENDSESSION`, mesmo com a tela ocupada num laço modal.
    aylis::platform::set_session_end_hook(crate::bridge::finish_recording_on_session_end);

    if !startup_check::enforce_runtime() {
        return;
    }
    crate::assets::remove_old_ui_folders();
    crate::autostart::repair();
    #[cfg(not(windows))]
    tray::set_callbacks(tray::Callbacks { on_command: Some(on_tray_command), ..Default::default() });

    #[cfg(windows)]
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok();
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let hinst: HINSTANCE = GetModuleHandleW(None).map(|h| HINSTANCE(h.0)).unwrap_or_default();
        let Some(host) = create_host_window(hinst) else {
            log::log("OBSUI.Run: CreateWindowExW (janela oculta) falhou.");
            return;
        };
        HOST_HWND.store(host.0 as isize, Ordering::SeqCst);
        mainthread::set_wake_window(host);
        tray::set_callbacks(tray::Callbacks { on_command: Some(on_tray_command), ..Default::default() });
    }

    let mut app = match app_view::create() {
        Ok(app) => app,
        Err(e) => {
            log!("UI: falha ao abrir o projeto aylis: {e}");
            #[cfg(windows)]
            unsafe {
                CoUninitialize()
            };
            return;
        }
    };
    let form: ComponentId = app.main_form;
    // Fora do Windows, a fila das workers acorda a tela pelo `Poster` do Aylis.
    #[cfg(not(windows))]
    mainthread::set_wake_poster(app.ui.poster());
    #[cfg(feature = "dev")]
    crate::tour::start(&mut app.ui);
    crate::generated::Form { id: form }.set_caption(&mut app.ui, window_title());
    // Nasce escondida: o 1º `restore_from_tray` põe no lugar (posição,
    // maximizada, minimizada) e só então mostra; no /autostart com bandeja ela
    // fica escondida.
    // Fora do Windows só na bandeja: no Wayland o form escondido nem ganha janela (o Aylis a
    // cria no `Show`), então o `on_window_created` não chegava e o `restore_from_tray` postado
    // antes do laço ficava na fila sem ninguém acordar a tela.
    if cfg!(windows) || start_in_tray {
        app.ui.set_start_hidden(form, true);
    }
    wstate(|s| {
        s.never_shown = true;
        // Convenção: depois de um início escondido, a janela volta maximizada.
        s.was_maximized = start_in_tray || start_minimized;
    });

    if start_in_tray {
        log::log("OBSUI.Run: /autostart — janela na bandeja.");
        tray::install(&window_title());
    } else {
        wstate(|s| s.start_minimized = start_minimized);
        restore_from_tray();
    }

    // Backend (atalhos, vigias, fila de transcrição) e interface sobem agora.
    if let Some(f) = hooks(|h| h.on_start) {
        f();
    }
    // Nasceu na bandeja: o ócio que hiberna já começa a contar.
    if start_in_tray {
        if let Some(f) = hooks(|h| h.on_window_hidden) {
            f();
        }
    }

    app.development();
    let options = app.options();
    if let Err(e) = aylis::platform::run_with(app.ui, form, options) {
        log!("UI: laco de eventos terminou com erro: {e}");
    }

    // Cleanup AQUI, com o STA da main ainda vivo: objetos COM
    // criados na main saem antes do CoUninitialize.
    tray::remove();
    if let Some(f) = hooks(|h| h.on_shutdown) {
        f();
    }
    release_thread_com();
    #[cfg(windows)]
    unsafe {
        let host = host_window();
        if !host.0.is_null() {
            let _ = DestroyWindow(host);
        }
        CoUninitialize();
    }
}
