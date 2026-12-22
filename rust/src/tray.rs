//! Ícone na bandeja do sistema: o `trayMain` (o `TrayIcon` do Aylis) do frmMain.
//!
//! * clique ou duplo clique: restaura a janela;
//! * clique direito: o menu — Iniciar/Parar gravação, Abrir, Iniciar com o Windows,
//!   Fechar —, montado na hora (o `on_context`), com o estado de agora;
//! * gravando, o selo do Aylis (a bolinha no canto, a cor `danger` do tema);
//! * o `WM_CLOSE` da janela principal vai pra bandeja em vez de fechar (a decisão é do
//!   bridge, via hook do `ui`).
//!
//! O Aylis recoloca o ícone quando o Explorer reinicia (o `TaskbarCreated`) e deixa o clique
//! chegar com o NoOBS elevado (o filtro de mensagens do UIPI). Main thread.

use std::cell::RefCell;

use aylis::prelude::Ui;

use crate::app_view::with_ui;
use crate::generated::{FrmMain, TrayMenuItem};
use crate::{autostart, lang, log};

pub const ID_TRAY_SHOW: i32 = 9001;
pub const ID_TRAY_AUTOSTART: i32 = 9002;
pub const ID_TRAY_QUIT: i32 = 9003;
pub const ID_TRAY_TOGGLE_RECORD: i32 = 9004;
/// "Tirar print" (só no Linux: o atalho global pode não registrar no Wayland).
pub const ID_TRAY_PRINT: i32 = 9005;

/// Callbacks que o `ui` (Abrir/Fechar) e o bridge (item de gravação) ligam.
#[derive(Clone, Copy, Default)]
pub struct Callbacks {
    pub on_command: Option<fn(i32)>,
    pub on_toggle_record: Option<fn()>,
    pub on_is_recording: Option<fn() -> bool>,
}

#[derive(Default)]
struct State {
    /// O ícone está (ou foi pedido) na bandeja.
    shown: bool,
    recording_now: bool,
    cb: Callbacks,
    /// O menu de agora: o id e o texto de cada item, na ordem dos `menu_items` (0: divisória).
    menu: Vec<(i32, String)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// O `trayMain` na tela, quando ela existe.
fn tray_do(f: impl FnOnce(&mut Ui, crate::generated::TrayIcon) + 'static) {
    with_ui(move |ui| {
        if let Some(frm) = FrmMain::components(ui) {
            f(ui, frm.trayMain);
        }
    });
}

/// O `ui` liga Abrir/Fechar; o bridge, o item de gravação. Mescla: quem não
/// passa um campo não apaga o do outro.
pub fn set_callbacks(cb: Callbacks) {
    with(|s| {
        if cb.on_command.is_some() {
            s.cb.on_command = cb.on_command;
        }
        if cb.on_toggle_record.is_some() {
            s.cb.on_toggle_record = cb.on_toggle_record;
        }
        if cb.on_is_recording.is_some() {
            s.cb.on_is_recording = cb.on_is_recording;
        }
    });
}

/// Põe o ícone na bandeja (com a dica e o selo de gravando de agora). `true`: ele está lá.
pub fn install(tooltip: &str) -> bool {
    let recording = with(|s| s.cb.on_is_recording).is_some_and(|f| f());
    let first = with(|s| {
        s.recording_now = recording;
        !std::mem::replace(&mut s.shown, true)
    });
    let tooltip = tooltip.to_owned();
    tray_do(move |ui, t| {
        t.set_hint(ui, tooltip);
        t.set_badge(ui, if recording { "•" } else { "" });
        t.set_visible(ui, true);
        // No Linux o painel (a extensão de AppIndicator do Ubuntu) abre o menu já publicado
        // no clique simples e só ativa no duplo: montado só no `on_context`, ele ia vazio.
        #[cfg(not(windows))]
        on_context(ui, t);
    });
    if first {
        log::log("Tray: icone na bandeja.");
    }
    true
}

pub fn remove() {
    if !with(|s| std::mem::replace(&mut s.shown, false)) {
        return;
    }
    tray_do(|ui, t| t.set_visible(ui, false));
}

/// Só a dica do ícone.
pub fn update_tooltip(tooltip: &str) {
    let tooltip = tooltip.to_owned();
    tray_do(move |ui, t| t.set_hint(ui, tooltip));
}

/// O aviso do sistema com a janela escondida (ex.: atalho de janela que não achou
/// nenhuma). Sem ícone, nada.
pub fn show_balloon(title: &str, message: &str) {
    if !with(|s| s.shown) {
        return;
    }
    let (title, message) = (title.to_owned(), message.to_owned());
    tray_do(move |ui, t| {
        if let Err(e) = t.show_balloon(ui, &title, &message) {
            log!("Tray: o aviso nao saiu ({e}).");
        }
    });
}

/// Liga e desliga o selo de "gravando" (a bolinha). Idempotente.
pub fn set_recording(on: bool) {
    if with(|s| std::mem::replace(&mut s.recording_now, on) == on) {
        return;
    }
    tray_do(move |ui, t| {
        t.set_badge(ui, if on { "•" } else { "" });
        // Linux: o menu publicado troca Iniciar/Parar gravação (veja o `install`).
        #[cfg(not(windows))]
        on_context(ui, t);
    });
    log!("Tray: selo de gravando {}.", if on { "ligado" } else { "desligado" });
}

/// O menu no tema do app (o bridge resolve `system` antes).
pub fn set_menu_theme(dark: bool) {
    tray_do(move |ui, t| t.set_menu_theme(ui, if dark { "dark" } else { "light" }));
}

/// O clique direito (`on_context` do `trayMain`): monta o menu com o estado de agora.
pub fn on_context(ui: &mut Ui, t: crate::generated::TrayIcon) {
    let cb = with(|s| s.cb);
    // (id, marcado); o id 0 é a divisória.
    let mut menu: Vec<(i32, bool)> = Vec::new();
    // Item de gravação só com os callbacks do bridge ligados.
    if cb.on_toggle_record.is_some() && cb.on_is_recording.is_some() {
        menu.push((ID_TRAY_TOGGLE_RECORD, false));
        #[cfg(not(windows))]
        menu.push((ID_TRAY_PRINT, false));
        menu.push((0, false));
    }
    menu.push((ID_TRAY_SHOW, false));
    menu.push((ID_TRAY_AUTOSTART, autostart::is_autostart_enabled()));
    menu.push((0, false));
    menu.push((ID_TRAY_QUIT, false));
    let items: Vec<TrayMenuItem> = menu
        .iter()
        .map(|&(id, checked)| TrayMenuItem { text: if id == 0 { String::new() } else { lang::tr(key_of(id)) }, separator: id == 0, checked, disabled: false })
        .collect();
    // O texto de cada item como foi mostrado: o `on_menu` acha o item por ele.
    with(|s| s.menu = menu.iter().zip(&items).map(|(&(id, _), item)| (id, item.text.clone())).collect());
    t.set_menu_items(ui, &items);
}

/// Um item do menu escolhido (`on_menu`, com o texto dele).
pub fn on_menu(text: &str) {
    let id = with(|s| s.menu.iter().find(|(id, t)| *id != 0 && t == text).map(|(id, _)| *id));
    match id {
        Some(id) => handle_command(id),
        None => log!("Tray: item do menu desconhecido ({text})."),
    }
}

/// O texto (a chave da tradução) de cada item.
fn key_of(id: i32) -> &'static str {
    match id {
        ID_TRAY_TOGGLE_RECORD => {
            if with(|s| s.cb.on_is_recording).is_some_and(|f| f()) {
                "Parar gravação"
            } else {
                "Iniciar gravação"
            }
        }
        ID_TRAY_SHOW => "Abrir",
        ID_TRAY_PRINT => "Tirar print",
        ID_TRAY_AUTOSTART => {
            if cfg!(windows) {
                "Iniciar com o Windows"
            } else {
                "Iniciar com o sistema"
            }
        }
        ID_TRAY_QUIT => "Fechar",
        _ => "",
    }
}

/// O clique (ou duplo clique) no ícone: abre a janela.
pub fn on_click() {
    handle_command(ID_TRAY_SHOW);
}

fn handle_command(id: i32) {
    let cb = with(|s| s.cb);
    match id {
        ID_TRAY_SHOW | ID_TRAY_QUIT => {
            if let Some(f) = cb.on_command {
                f(id);
            }
        }
        // Sem dar, o motivo aparece na interface.
        ID_TRAY_AUTOSTART => {
            crate::bridge::shell::handle_set_autostart(!autostart::is_autostart_enabled());
            // Linux: a marca do item no menu publicado (veja o `install`).
            #[cfg(not(windows))]
            tray_do(on_context);
        }
        ID_TRAY_TOGGLE_RECORD => {
            if let Some(f) = cb.on_toggle_record {
                f();
            }
        }
        ID_TRAY_PRINT => {
            // O menu do painel ainda está na tela quando o item chega: o print espera ele
            // fechar, senão sai congelado na imagem.
            with_ui(|ui| {
                ui.set_timeout(300, |_| {
                    if !crate::bridge::trigger_screenshot() {
                        log!("Tray: nenhum atalho de print configurado.");
                    }
                });
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static TOGGLED: Cell<u32> = const { Cell::new(0) };
    }

    /// O item de gravação escolhido no menu chega ao bridge (o `key_of` dele lê o `STATE`:
    /// achar o item não pode segurar o `STATE`), mesmo que a gravação tenha mudado de estado
    /// entre abrir o menu e clicar.
    #[test]
    fn o_item_de_gravacao_do_menu_chega_ao_bridge() {
        set_callbacks(Callbacks { on_command: None, on_toggle_record: Some(|| TOGGLED.with(|t| t.set(t.get() + 1))), on_is_recording: Some(|| true) });
        with(|s| s.menu = vec![(ID_TRAY_TOGGLE_RECORD, lang::tr("Iniciar gravação")), (0, String::new())]);
        on_menu(&lang::tr("Iniciar gravação"));
        assert_eq!(TOGGLED.with(Cell::get), 1);
        on_menu("um item que não existe");
        assert_eq!(TOGGLED.with(Cell::get), 1);
    }
}
