//! Indicador NA TELA, excluído da própria gravação: o form `frmRecIndicator`.
//!
//! Uma janelinha sempre por cima com uma bolinha e um tempo, em dois estados que nunca
//! coexistem (o buffer para enquanto a gravação manual roda):
//! * [`Mode::Recording`] — bolinha VERMELHA pulsando + tempo gravado;
//!   pausada, duas barras âmbar fixas e o tempo parado. Clicar para.
//! * [`Mode::Buffer`] — bolinha VERDE fixa + "guardado / teto". Clicar salva.
//!   Não pulsa de propósito: de canto de olho, confundir "guardando na RAM"
//!   com "gravando em disco" é o erro caro.
//!
//! O truque é o `capture_excluded` do `WindowSettings` do form: o usuário vê, a captura
//! mostra o desktop atrás. Exige Windows 10 2004+; sem isso (e no Linux, onde nenhum sistema
//! tira uma janela da gravação) NÃO mostra — senão apareceria dentro da gravação.
//!
//! Com app em TELA CHEIA na frente fica escondido: uma janela por cima tira o
//! jogo da apresentação direta e custa ~40% de FPS (medido). O tique de 500 ms
//! o traz de volta quando o jogo sai da frente. Essa detecção é nossa (Win32): a do Aylis
//! conta também qualquer janela sempre-por-cima do tamanho do monitor (veja
//! [`fullscreen_app_active`]).
//!
//! Main thread. Quem chama não tem o `Ui`: o estado muda na hora e a janela o acompanha na
//! fila da tela ([`sync`]).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use aylis::core::{WindowCommand, WindowPlacement};
use aylis::prelude::*;

use crate::generated::{FrmRecIndicator, FrmRecIndicatorComponents};
use crate::log;

/// Pulso da bolinha (1 Hz) + reavalia tempo e tela cheia.
const TICK_MS: u64 = 500;
/// Distância do canto, em px lógicos.
const MARGIN: f32 = 24.0;
/// Largura do pill na gravação; o do buffer cabe "12:34 / 60:00".
const W_REC: f32 = 116.0;
const W_BUFFER: f32 = 140.0;
const H: f32 = 34.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Valor do config → canto; qualquer outro = superior direito.
pub fn parse_corner(s: &str) -> Corner {
    match s.to_ascii_lowercase().as_str() {
        "top-left" => Corner::TopLeft,
        "bottom-left" => Corner::BottomLeft,
        "bottom-right" => Corner::BottomRight,
        _ => Corner::TopRight,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Recording,
    Buffer,
}

struct State {
    /// Pedido na tela (a janela o acompanha na fila da tela).
    active: bool,
    /// Muda a cada vez que ele aparece: o tique da vez anterior para sozinho.
    turn: u32,
    form: Option<FrmRecIndicatorComponents>,
    /// A janela já foi aberta (com um jogo na frente, ela só abre quando ele sai).
    shown: bool,
    start: Instant,
    corner: Corner,
    opacity: i32,
    dot_on: bool,
    mode: Mode,
    max_sec: i32,
    clickable: bool,
    /// Escondido porque um app em tela cheia está na frente.
    fullscreen_hidden: bool,
    /// Pausada (só na gravação): o tempo para em `pause_at`.
    pause_at: Option<Instant>,
    on_click: Option<fn()>,
}

thread_local! {
    static S: RefCell<State> = RefCell::new(State {
        active: false,
        turn: 0,
        form: None,
        shown: false,
        start: Instant::now(),
        corner: Corner::TopRight,
        opacity: 100,
        dot_on: true,
        mode: Mode::Recording,
        max_sec: 0,
        clickable: true,
        fullscreen_hidden: false,
        pause_at: None,
        on_click: None,
    });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    S.with(|s| f(&mut s.borrow_mut()))
}

/// Config `fullscreenDetect` (padrão ligado). Desligado, ninguém se esconde
/// nem pausa por tela cheia.
static FULLSCREEN_DETECT: AtomicBool = AtomicBool::new(true);

pub fn set_fullscreen_detect(enabled: bool) {
    FULLSCREEN_DETECT.store(enabled, Ordering::SeqCst);
}

/// Disparado (na main, dentro do evento do form) no clique. O bridge
/// decide pelo estado — parar ou salvar — e age DIFERIDO.
pub fn set_on_click(f: fn()) {
    with(|s| s.on_click = Some(f));
}

/// O form é o indicador? (Os avisos do app não vão para dentro dele: `app_view::show_toast`.)
pub fn is_form(form: ComponentId) -> bool {
    with(|s| s.form.is_some_and(|f| f.form.id == form))
}

/// O programa da frente está em tela cheia (sem como saber aqui: não).
#[cfg(not(windows))]
pub fn fullscreen_app_active() -> bool {
    false
}

#[cfg(not(windows))]
pub fn foreground_desc() -> String {
    String::new()
}

/// App em TELA CHEIA na frente? (jogo, inclusive sem borda; vídeo em tela
/// cheia). Qualquer thread. Tela cheia = a janela EM FOCO cobre o monitor
/// inteiro, ou D3D exclusivo. NÃO o `QUNS_BUSY` (que o `foreground_fullscreen` do Aylis
/// conta): ele vale para qualquer janela sempre-por-cima do tamanho do monitor — um app de
/// marca d'água deixava o indicador sumido e as prévias congeladas para sempre. Marca d'água
/// nunca tem o foco; jogo sempre tem.
#[cfg(windows)]
pub fn fullscreen_app_active() -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONULL};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
    use windows::Win32::UI::WindowsAndMessaging::*;

    if !FULLSCREEN_DETECT.load(Ordering::SeqCst) {
        return false;
    }
    unsafe {
        if SHQueryUserNotificationState().ok() == Some(QUNS_RUNNING_D3D_FULL_SCREEN) {
            return true;
        }
        let fg = GetForegroundWindow();
        if fg.0.is_null() || !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return false;
        }
        // A área de trabalho, a barra de tarefas e as prévias dela (as do Windows 11, com o foco
        // enquanto aparecem) também são do tamanho do monitor.
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls) as usize;
        let cls = String::from_utf16_lossy(&cls[..n]);
        if ["Progman", "WorkerW", "Shell_TrayWnd", "XamlExplorerHostIslandWindow"].iter().any(|c| cls.eq_ignore_ascii_case(c)) {
            return false;
        }
        // Maximizada com barra de título: com a barra de tarefas oculta ela
        // cobre o monitor, mas navegador maximizado não é jogo.
        if IsZoomed(fg).as_bool() && (GetWindowLongW(fg, GWL_STYLE) as u32 & WS_CAPTION.0) == WS_CAPTION.0 {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return false;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONULL);
        if mon.is_invalid() {
            return false;
        }
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// A janela em foco, pro log (`classe "título" WxH`): quem foi tomado por
/// tela cheia.
#[cfg(windows)]
pub fn foreground_desc() -> String {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextW};
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return "nenhuma".into();
        }
        let mut cls = [0u16; 64];
        let n = GetClassNameW(fg, &mut cls) as usize;
        let mut title = [0u16; 80];
        let tn = GetWindowTextW(fg, &mut title) as usize;
        let mut r = RECT::default();
        let _ = GetWindowRect(fg, &mut r);
        format!(
            "{} \"{}\" {}x{} em ({}, {})",
            String::from_utf16_lossy(&cls[..n]),
            String::from_utf16_lossy(&title[..tn]),
            r.right - r.left,
            r.bottom - r.top,
            r.left,
            r.top
        )
    }
}

/// O sistema tira uma janela da captura (o `capture_excluded`): Windows 10 2004 ou mais novo.
fn capture_exclusion() -> bool {
    crate::win::windows_build() >= 19041
}

/// 20..100% → 0,2..1 (abaixo de 20% seria invisível demais).
fn opacity(pct: i32) -> f64 {
    f64::from(pct.clamp(20, 100)) / 100.0
}

fn elapsed_str(s: &State) -> String {
    let now = s.pause_at.unwrap_or_else(Instant::now);
    let secs = now.saturating_duration_since(s.start).as_secs();
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60)
}

/// "guardado / teto" (m:ss). O guardado satura no teto — é o que o buffer faz.
fn held_str(s: &State) -> String {
    let mut secs = s.start.elapsed().as_secs() as i64;
    if s.max_sec > 0 {
        secs = secs.min(s.max_sec as i64);
    }
    let max = s.max_sec as i64;
    format!("{}:{:02} / {}:{:02}", secs / 60, secs % 60, max / 60, max % 60)
}

/// Onde a janela de `w`×`h` px fica: o canto da área de trabalho `(x, y, largura, altura)`.
fn place_at(corner: Corner, (wx, wy, ww, wh): (i32, i32, i32, i32), w: i32, h: i32, margin: i32) -> (i32, i32) {
    let (left, top) = (wx + margin, wy + margin);
    let (right, bottom) = (wx + ww - w - margin, wy + wh - h - margin);
    match corner {
        Corner::TopLeft => (left, top),
        Corner::BottomLeft => (left, bottom),
        Corner::BottomRight => (right, bottom),
        Corner::TopRight => (right, top),
    }
}

/// O lugar da janela no monitor PRINCIPAL (sem a barra de tarefas), em pixels físicos.
fn target(ui: &Ui, corner: Corner, w: f32) -> WindowPlacement {
    let k = ui.system_scale().max(1.0) as f32;
    let (pw, ph) = ((w * k).round() as i32, (H * k).round() as i32);
    let mons = ui.monitors();
    let work = mons.iter().find(|m| m.primary).or(mons.first()).map_or((0, 0, 1280, 720), |m| (m.work_x, m.work_y, m.work_width as i32, m.work_height as i32));
    let (x, y) = place_at(corner, work, pw, ph, (MARGIN * k).round() as i32);
    WindowPlacement { x, y, width: pw as u32, height: ph as u32, ..Default::default() }
}

fn set(ui: &mut Ui, id: ComponentId, prop: &str, value: impl Into<PropValue>) {
    if let Err(e) = ui.set_prop(id, prop, value) {
        log!("RecIndicator: {prop} nao mudou ({e}).");
    }
}

/// A janela acompanha o estado: abre, muda de lugar, de modo e de opções, ou fecha.
fn sync(ui: &mut Ui) {
    if !with(|s| s.active) {
        close(ui);
        return;
    }
    let f = match with(|s| s.form).filter(|f| ui.contains(f.form.id)) {
        Some(f) => f,
        None => match create(ui) {
            Ok(f) => f,
            Err(e) => {
                log!("RecIndicator: o form nao abriu ({e}).");
                with(|s| s.active = false);
                return;
            }
        },
    };
    let (mode, corner, pct, clickable) = with(|s| (s.mode, s.corner, s.opacity, s.clickable));
    let w = if mode == Mode::Buffer { W_BUFFER } else { W_REC };
    let at = target(ui, corner, w);
    set(ui, f.pnlRec.id, "opacity", opacity(pct));
    set(ui, f.wsRec.id, "click_through", !clickable);
    refresh(ui, f);
    let fs = fullscreen_app_active();
    let was = with(|s| std::mem::replace(&mut s.fullscreen_hidden, fs));
    if fs {
        // Com jogo em tela cheia continua ESCONDIDA: salvar ou trocar de modo não a traz por
        // cima dele; quando ele sai, o tique a mostra no lugar.
        if !was {
            log!("RecIndicator: escondido (app em tela cheia: {}).", foreground_desc());
            hide_window(ui, f.form.id);
        }
        return;
    }
    put(ui, f, w, at);
}

fn create(ui: &mut Ui) -> Result<FrmRecIndicatorComponents, String> {
    let form = FrmRecIndicator::create(ui).map_err(|e| e.to_string())?;
    let f = FrmRecIndicator::components_of(ui, form).ok_or("os componentes do frmRecIndicator")?;
    ui.on(f.pnlRec.id, "on_pointer_up", |_, _, args| {
        // Quem decide é o bridge, pelo estado, e DIFERIDO.
        if matches!(args, EventArgs::Pointer(e) if e.button == PointerButton::Primary) {
            if let Some(f) = with(|s| s.on_click) {
                f();
            }
        }
    });
    with(|s| {
        s.form = Some(f);
        s.shown = false;
        s.fullscreen_hidden = false;
    });
    Ok(f)
}

/// As medidas do form (de `w` px lógicos) na escala `k` do sistema: em pixels físicos
/// (`physical_pixels`) o Aylis não aplica escala nem zoom.
fn fit(ui: &mut Ui, f: FrmRecIndicatorComponents, w: f32, k: f32) {
    if let Some(cb) = ui.control_mut(f.form.id) {
        cb.set_size((w * k).round(), (H * k).round());
    }
    for (id, x, y, width, height) in [
        (f.elpDot.id, 11.0, 11.0, 12.0, 12.0),
        (f.recPauseLeft.id, 11.0, 11.0, 4.0, 12.0),
        (f.recPauseRight.id, 19.0, 11.0, 4.0, 12.0),
        (f.lblRecTime.id, 31.0, 0.0, w - 37.0, H),
    ] {
        for (prop, v) in [("left", x), ("top", y), ("width", width), ("height", height)] {
            set(ui, id, prop, f64::from(v * k));
        }
    }
    set(ui, f.lblRecTime.id, "font_size", f64::from(15.0 * k));
    set(ui, f.recPill.id, "radius", f64::from(5.0 * k));
}

/// Mostra a janela em `at` (abrindo, ou de volta), sem tomar o foco.
fn put(ui: &mut Ui, f: FrmRecIndicatorComponents, w: f32, at: WindowPlacement) {
    let form = f.form.id;
    let k = ui.system_scale().max(1.0) as f32;
    fit(ui, f, w, k);
    if with(|s| std::mem::replace(&mut s.shown, true)) {
        ui.window_command(form, WindowCommand::Place { monitor: usize::MAX, x: at.x, y: at.y, width: at.width, height: at.height, activate: false });
        ui.window_command(form, WindowCommand::UpdateLevel);
        return;
    }
    ui.set_window_placement(form, at);
    // Sem dona: a janela principal pode estar escondida na bandeja.
    if let Err(e) = ui.show_owned(form, None) {
        log!("RecIndicator: a janela nao abriu ({e}).");
    }
}

fn hide_window(ui: &mut Ui, form: ComponentId) {
    if with(|s| s.shown) {
        ui.window_command(form, WindowCommand::Hide);
    }
}

fn close(ui: &mut Ui) {
    let Some(f) = with(|s| {
        s.shown = false;
        s.fullscreen_hidden = false;
        s.form.take()
    }) else {
        return;
    };
    if ui.is_open(f.form.id) {
        ui.close(f.form.id);
        // Sem trazer a janela principal para a frente (como o print fixado).
        let _ = ui.take_activation();
    } else {
        ui.free(f.form.id);
    }
    log::log("RecIndicator: escondido.");
}

/// O tempo, a bolinha e o símbolo da pausa.
fn refresh(ui: &mut Ui, f: FrmRecIndicatorComponents) {
    let (text, paused, dot) = with(|s| {
        let text = if s.mode == Mode::Buffer { held_str(s) } else { elapsed_str(s) };
        let dot = match (s.mode, s.dot_on) {
            (Mode::Buffer, _) => "#10B981",
            (_, true) => "#F03E3E",
            (_, false) => "#6E2222",
        };
        // Pausada: duas barras âmbar FIXAS (pulsar diria "gravando").
        (text, s.pause_at.is_some() && s.mode == Mode::Recording, dot)
    });
    set(ui, f.lblRecTime.id, "text", text);
    set(ui, f.elpDot.id, "fill", dot);
    set(ui, f.elpDot.id, "visible", !paused);
    set(ui, f.recPauseLeft.id, "visible", paused);
    set(ui, f.recPauseRight.id, "visible", paused);
}

/// 500 ms: some com a tela cheia na frente (e volta quando ela sai) e anda o tempo.
fn tick(ui: &mut Ui, turn: u32) {
    let Some(f) = with(|s| s.form.filter(|_| s.active && s.turn == turn)) else { return };
    let fs = fullscreen_app_active();
    if with(|s| s.fullscreen_hidden) != fs {
        if !fs {
            log::log("RecIndicator: de volta (sem app em tela cheia).");
        }
        sync(ui);
    }
    // Pulso só na gravação; no buffer a bolinha fica acesa.
    with(|s| s.dot_on = s.mode == Mode::Buffer || !s.dot_on);
    if !fs {
        refresh(ui, f);
    }
    arm(ui, turn);
}

fn arm(ui: &mut Ui, turn: u32) {
    ui.set_timeout(TICK_MS, move |ui| tick(ui, turn));
}

/// Opacidade ao vivo (slider das Configurações). No-op sem overlay.
pub fn set_opacity(pct: i32) {
    with(|s| s.opacity = pct);
    crate::app_view::with_ui(|ui| {
        if let Some(f) = with(|s| s.form) {
            let pct = with(|s| s.opacity);
            set(ui, f.pnlRec.id, "opacity", opacity(pct));
        }
    });
}

/// Desligado, o mouse atravessa a janela e o clique cai no que está embaixo (o overlay pode
/// cobrir um botão útil).
pub fn set_clickable(clickable: bool) {
    with(|s| s.clickable = clickable);
    crate::app_view::with_ui(|ui| {
        if let Some(f) = with(|s| s.form) {
            let clickable = with(|s| s.clickable);
            set(ui, f.wsRec.id, "click_through", !clickable);
        }
    });
}

/// Pausada: o tempo congela e a bolinha vira o símbolo de pausa. `start` é o
/// início JÁ descontado da pausa (o bridge o empurra pra frente ao retomar).
pub fn set_paused(paused: bool, start: Instant) {
    with(|s| {
        s.start = start;
        if paused && s.pause_at.is_none() {
            s.pause_at = Some(Instant::now());
        } else if !paused {
            s.pause_at = None;
        }
    });
    crate::app_view::with_ui(|ui| {
        if let Some(f) = with(|s| s.form) {
            refresh(ui, f);
        }
    });
}

/// Mostra no canto do monitor principal contando desde `start`. Já visível:
/// reposiciona e reaplica, inclusive trocando de modo. `max_sec` é o teto do
/// buffer (só no modo buffer). Sem exclusão de captura no sistema, não mostra.
pub fn show(corner: Corner, start: Instant, opacity_pct: i32, mode: Mode, max_sec: i32, clickable: bool) {
    let new_turn = with(|s| {
        s.start = start;
        s.corner = corner;
        s.opacity = opacity_pct;
        s.dot_on = true;
        // Mostrar de novo é sempre "correndo"; quem está pausado reaplica.
        s.pause_at = None;
        s.mode = mode;
        s.max_sec = max_sec;
        s.clickable = clickable;
        if s.active || !capture_exclusion() {
            return None;
        }
        s.active = true;
        s.turn = s.turn.wrapping_add(1);
        Some(s.turn)
    });
    if !with(|s| s.active) {
        log::log("RecIndicator: o sistema nao tira uma janela da captura; indicador NAO sera mostrado.");
        return;
    }
    crate::app_view::with_ui(move |ui| {
        sync(ui);
        if let Some(turn) = new_turn {
            arm(ui, turn);
        }
    });
    if new_turn.is_some() {
        log!("RecIndicator: mostrado (modo={mode:?}, canto={corner:?}, opac={opacity_pct}%, clique={clickable}).");
    }
}

/// Esconde e destrói. Idempotente.
pub fn hide() {
    if with(|s| std::mem::replace(&mut s.active, false)) {
        crate::app_view::with_ui(sync);
    }
}

pub fn is_showing() -> bool {
    with(|s| s.active)
}

/// Modo do overlay visível (só faz sentido com [`is_showing`]).
pub fn current_mode() -> Mode {
    with(|s| s.mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aylis::headless::Headless;
    use std::time::Duration;

    #[test]
    fn canto_invalido_vira_superior_direito() {
        assert_eq!(parse_corner("Bottom-Left"), Corner::BottomLeft);
        assert_eq!(parse_corner("meio"), Corner::TopRight);
    }

    #[test]
    fn opacidade_limitada() {
        assert_eq!(opacity(5), 0.2);
        assert_eq!(opacity(100), 1.0);
        assert_eq!(opacity(150), 1.0);
        assert_eq!(opacity(90), 0.9);
    }

    /// Os quatro cantos da área de trabalho (um monitor à esquerda do principal tem x negativo).
    #[test]
    fn lugar_nos_quatro_cantos() {
        let work = (-1920, 0, 1920, 1040);
        assert_eq!(place_at(Corner::TopLeft, work, 116, 34, 24), (-1896, 24));
        assert_eq!(place_at(Corner::TopRight, work, 116, 34, 24), (-140, 24));
        assert_eq!(place_at(Corner::BottomLeft, work, 116, 34, 24), (-1896, 982));
        assert_eq!(place_at(Corner::BottomRight, work, 116, 34, 24), (-140, 982));
    }

    fn app() -> Headless {
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        app.headless()
    }

    fn state(mode: Mode, start: Instant) {
        set_fullscreen_detect(false);
        with(|s| {
            s.active = true;
            s.turn = 1;
            s.mode = mode;
            s.start = start;
            s.max_sec = 60;
            s.opacity = 90;
            s.clickable = false;
            s.pause_at = None;
            s.dot_on = true;
        });
    }

    fn get(h: &Headless, id: ComponentId, prop: &str) -> PropValue {
        h.ui.get_prop(id, prop).unwrap()
    }

    /// Fora da captura, sem tomar o foco e atravessável sem o clique; a gravação e o buffer
    /// têm a sua largura e o seu tempo; a pausa troca a bolinha pelas barras; some ao parar.
    #[test]
    fn mostra_troca_de_modo_pausa_e_some() {
        let _t = crate::testkit::begin();
        let mut h = app();
        state(Mode::Recording, Instant::now() - Duration::from_secs(3725));
        sync(&mut h.ui);
        h.settle();
        let f = with(|s| s.form).expect("o form");
        assert!(h.ui.is_open(f.form.id) && is_form(f.form.id));
        let o = h.ui.window_options(f.form.id);
        assert!(o.capture_excluded && o.no_activate && o.click_through && !o.alt_tab);
        assert_eq!(get(&h, f.lblRecTime.id, "text"), PropValue::String("01:02:05".into()));
        assert_eq!(h.ui.control(f.form.id).map(|c| c.width()), Some(W_REC));
        // Em 150% o conteúdo cresce com a janela (o texto ficava pequeno, no alto dela).
        fit(&mut h.ui, f, W_REC, 1.5);
        h.settle();
        let r = |id| h.ui.control(id).map(|c| (c.left(), c.top(), c.width(), c.height()));
        assert_eq!(r(f.form.id).map(|r| (r.2, r.3)), Some((174.0, 51.0)));
        assert_eq!(r(f.elpDot.id), Some((16.5, 16.5, 18.0, 18.0)));
        assert_eq!(r(f.lblRecTime.id), Some((46.5, 0.0, 118.5, 51.0)));
        assert!(matches!(get(&h, f.lblRecTime.id, "font_size"), PropValue::Float(v) if v == 22.5));
        fit(&mut h.ui, f, W_REC, 1.0);

        with(|s| s.pause_at = Some(Instant::now()));
        refresh(&mut h.ui, f);
        assert_eq!(get(&h, f.elpDot.id, "visible"), PropValue::Bool(false));
        assert_eq!(get(&h, f.recPauseLeft.id, "visible"), PropValue::Bool(true));

        state(Mode::Buffer, Instant::now() - Duration::from_secs(95));
        sync(&mut h.ui);
        h.settle();
        assert_eq!(get(&h, f.lblRecTime.id, "text"), PropValue::String("1:00 / 1:00".into()));
        assert_eq!(get(&h, f.elpDot.id, "visible"), PropValue::Bool(true));
        assert_eq!(h.ui.control(f.form.id).map(|c| c.width()), Some(W_BUFFER));

        with(|s| s.active = false);
        sync(&mut h.ui);
        h.settle();
        assert!(!h.ui.is_open(f.form.id));
        assert!(with(|s| s.form.is_none()));
    }
}
