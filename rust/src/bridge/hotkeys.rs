//! Aba Atalhos: registro e execução da lista (`crate::hotkeys` é o modelo).
//!
//! * Cada item vira um `GlobalHotkey` do Aylis no frmMain (o Ctrl+Pause, que o
//!   Windows entrega como Ctrl+Break, o Aylis já trata; a Print Screen vai com o
//!   `swallow`, que a tira do Windows).
//! * Os de `replay` só são registrados com o buffer LIGADO: desligado, a
//!   combinação volta a ser dos outros programas.
//! * Combinação repetida: vale a PRIMEIRA da lista (o Windows aceita um
//!   registro por combinação); as outras ficam marcadas pra a tela avisar.
//! * Qualquer atalho de gravação (record/window/area) PARA a gravação em
//!   curso e CANCELA a contagem regressiva.
//!
//! Mensagens: `get_hotkeys` / `set_hotkeys {items}` → `hotkeys_state
//! {items, status, delayMax}`; `define_hotkey_area {index}` escolhe o
//! retângulo de um item de área; `trigger_hotkey {index}` executa um item
//! (o seletor "Capturar... → Área" usa pros atalhos com área salva).
//! Os atalhos ficam na janela oculta (`ui`): valem com a janela do app na
//! bandeja, e o de gravar grava sem mostrá-la.

use std::cell::{Cell, RefCell};

use serde_json::json;
#[cfg(any(test, feature = "app-tests"))]
use serde_json::Value;

use crate::engine::AreaRect;
use crate::hotkeys::{self, Item, Mode, ShotTarget};
use crate::{area_select, hotkey, lang, log, print_editor, screenshot};

use super::{area, countdown, post_error, post_json, recording, replay, window_record};

thread_local! {
    static LIST: RefCell<Vec<Item>> = const { RefCell::new(Vec::new()) };
    static LOADED: Cell<bool> = const { Cell::new(false) };
    /// Situação de cada item, pra a tela: "" ok, ou o motivo.
    static STATUS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    /// Os `GlobalHotkey` do Aylis registrados agora (um por item).
    static REGISTERED: RefCell<Vec<aylis::prelude::ComponentId>> = const { RefCell::new(Vec::new()) };
    /// Conta os `apply`: o registro e a recusa de uma lista velha não valem mais.
    static GENERATION: Cell<u64> = const { Cell::new(0) };
    /// Item cuja área está sendo escolhida (`define_hotkey_area`).
    static DEFINING: Cell<Option<usize>> = const { Cell::new(None) };
    /// Atraso do atalho de área sem retângulo, enquanto o usuário seleciona.
    static SELECT_DELAY: Cell<u32> = const { Cell::new(0) };
    /// O Timelapse desse atalho, enquanto o usuário seleciona.
    static SELECT_TIMELAPSE: Cell<bool> = const { Cell::new(false) };
    /// O "Abrir no visualizador" do atalho de print, enquanto o editor está aberto.
    static SHOT_OPEN: Cell<bool> = const { Cell::new(false) };
}

/// A lista, lida do config (com a migração das chaves antigas) no 1º uso.
fn list() -> Vec<Item> {
    if !LOADED.with(|l| l.replace(true)) {
        LIST.with(|l| *l.borrow_mut() = hotkeys::load());
    }
    LIST.with(|l| l.borrow().clone())
}

fn set_list(list: Vec<Item>) {
    hotkeys::save(&list);
    LOADED.with(|l| l.set(true));
    LIST.with(|l| *l.borrow_mut() = list);
}

/// Primeira combinação do modo (dica dos botões da tela principal).
/// Atalhos de área com retângulo salvo: (índice, largura, altura, atalho). O
/// seletor "Capturar..." mostra um botão pra cada.
pub fn saved_areas() -> Vec<(usize, i32, i32, String)> {
    list()
        .iter()
        .enumerate()
        .filter(|(_, it)| it.mode == Mode::Area)
        .filter_map(|(i, it)| it.area.map(|a| (i, a.w, a.h, it.hotkey.clone())))
        .collect()
}

pub fn spec_of(mode: Mode) -> String {
    hotkeys::first_spec(&list(), mode)
}

/// Solta os atalhos registrados (libera os `GlobalHotkey`).
fn unregister_all() {
    GENERATION.with(|g| g.set(g.get() + 1));
    let ids = REGISTERED.with(|r| std::mem::take(&mut *r.borrow_mut()));
    if !ids.is_empty() {
        crate::app_view::with_ui(move |ui| {
            for id in ids {
                ui.free(id);
            }
        });
    }
}

/// Registra os atalhos `wanted` (índice do item, atalho no formato do Aylis, engolir a tecla)
/// como `GlobalHotkey` do Aylis, no frmMain. O Aylis registra numa thread dele (o
/// `RegisterHotKey`; com `swallow`, o hook de teclado que tira a tecla do Windows) e avisa a
/// recusa no `on_error`: o item fica "busy" e a tela é avisada.
fn register(wanted: Vec<(usize, String, bool)>) {
    let generation = GENERATION.with(Cell::get);
    crate::app_view::with_ui(move |ui| {
        // Um `apply` mais novo já trocou a lista.
        if GENERATION.with(Cell::get) != generation {
            return;
        }
        let Some(parent) = crate::app_view::main_form() else { return };
        let mut ids = Vec::with_capacity(wanted.len());
        for (index, shortcut, swallow) in wanted {
            let mut hk = aylis::prelude::GlobalHotkey::default();
            hk.shortcut = shortcut;
            hk.swallow = swallow;
            let id = ui.add(hk, parent);
            ui.on(id, "on_press", move |_ui, _, _| {
                log!("Hotkey: item {index} disparado.");
                trigger(index);
            });
            ui.on(id, "on_error", move |_ui, _, args| {
                let why = match args {
                    aylis::prelude::EventArgs::Text(t) => t.clone(),
                    _ => String::new(),
                };
                if GENERATION.with(Cell::get) != generation {
                    return;
                }
                log!("Atalhos: o item {index} nao registrou ({why}) — em uso por outro programa?");
                STATUS.with(|s| {
                    if let Some(st) = s.borrow_mut().get_mut(index) {
                        *st = "busy";
                    }
                });
                push_state();
            });
            aylis::prelude::GlobalHotkey::apply(ui, id);
            ids.push(id);
        }
        REGISTERED.with(|r| *r.borrow_mut() = ids);
    });
}

/// (Re)registra a lista inteira. Chamado no init, a cada mudança da lista e
/// quando o buffer liga/desliga.
pub fn apply() {
    unregister_all();
    let list = list();
    let dups = hotkeys::duplicates(&list);
    let replay_on = replay::replay_active();
    let mut status = Vec::with_capacity(list.len());
    let mut wanted = Vec::new();
    // Sem a tela do Aylis (os testes), nada registra: os itens válidos ficam "busy".
    let no_ui = crate::app_view::poster().is_none();
    for (i, it) in list.iter().enumerate() {
        let st: &'static str = (|| {
            if it.hotkey.is_empty() {
                return "empty";
            }
            if dups.contains(&i) {
                return "duplicate";
            }
            let Some(hk) = hotkey::parse_hotkey(&it.hotkey) else { return "invalid" };
            if hotkey::reserved_reason(hk.modifiers, hk.vk).is_some() {
                return "reserved";
            }
            if it.mode == Mode::Replay && !replay_on {
                return "inactive";
            }
            let Some(shortcut) = hotkey::aylis_shortcut(hk) else { return "invalid" };
            if no_ui {
                return "busy";
            }
            // A Print Screen sai do Windows (sem a Ferramenta de Captura junto): o `swallow`.
            wanted.push((i, shortcut, hk.vk == hotkey::VK_SNAPSHOT));
            ""
        })();
        status.push(st);
    }
    log!("Atalhos: {} de {} pedido(s) ao Aylis.", wanted.len(), list.len());
    STATUS.with(|s| *s.borrow_mut() = status);
    register(wanted);
}

pub fn push_state() {
    // A situação sai do registro: sem um `apply` ainda (tela pediu antes do
    // init), faz agora.
    if STATUS.with(|s| s.borrow().len()) != list().len() {
        apply();
    }
    let items = list();
    let status: Vec<&'static str> = STATUS.with(|s| s.borrow().clone());
    let defining = DEFINING.with(Cell::get);
    crate::view::call(move |v| v.hotkeys_state(&items, &status, hotkeys::DELAY_MAX, defining));
}

/// A tela das Configurações manda a lista inteira a cada mudança.
pub fn handle_set_items(items: Vec<Item>) {
    set_list(items);
    apply();
    push_state();
    // A dica do botão "Salvar trecho" mostra o atalho.
    replay::push_replay_state();
}

/// `set_hotkeys` dos testes (a tela de Configurações chama `handle_set_items`).
#[cfg(any(test, feature = "app-tests"))]
pub fn handle_set_hotkeys(items: &Value) {
    handle_set_items(hotkeys::list_from_json(items));
}

/// `reset_hotkeys` ("Restaurar padrões"): gravar, salvar trecho e print.
pub fn handle_reset() {
    handle_set_items(hotkeys::defaults());
}

/// `define_hotkey_area`: a seleção de sempre, mas só GUARDA o retângulo no item.
pub fn handle_define_area(index: usize) {
    if area_select::is_active() || countdown::active() || list().len() <= index {
        return;
    }
    DEFINING.with(|d| d.set(Some(index)));
    if !area_select::start_with_hint(on_area_defined, "Arraste para escolher a área do atalho  •  Esc cancela") {
        DEFINING.with(|d| d.set(None));
    }
    push_state();
}

fn on_area_defined(area: Option<AreaRect>) {
    let index = DEFINING.with(|d| d.take());
    if let (Some(i), Some(a)) = (index, area) {
        let mut l = list();
        if let Some(it) = l.get_mut(i).filter(|it| it.mode.uses_area()) {
            it.area = Some(a);
            set_list(l);
        }
        log!("Atalhos: area do item {i} = {}x{} em ({}, {}).", a.w, a.h, a.x, a.y);
    }
    // Cancelada também responde: a tela sai do "escolhendo".
    push_state();
}

/// Executa o item `index` (atalho ou o seletor).
pub fn trigger(index: usize) {
    let Some(it) = list().get(index).cloned() else {
        log!("Atalhos: item {index} nao existe.");
        return;
    };
    log!("Atalhos: \"{}\" ({}).", it.hotkey, it.mode.as_str());
    if it.mode == Mode::Replay {
        replay::handle_save_replay();
        return;
    }
    // O print não mexe na gravação nem na contagem.
    if it.mode == Mode::Screenshot {
        take_screenshot(&it);
        return;
    }
    // Atalho de gravação: na contagem cancela, gravando para.
    if countdown::cancel() {
        return;
    }
    if recording::recording_active() {
        recording::handle_record_stop();
        return;
    }
    if area_select::is_active() {
        return;
    }
    match it.mode {
        Mode::Record => countdown::start(countdown::Target::Screens, it.delay_sec),
        Mode::Window => {
            if it.title.trim().is_empty() {
                post_error(lang::tr("O atalho de janela está sem o texto do título."));
                return;
            }
            window_record::record_by_title(it.title.clone(), it.app_audio, it.delay_sec);
        }
        Mode::Area => match it.area {
            Some(saved) => match area::clamp_to_screen(saved) {
                Some(a) => {
                    // O Timelapse é o deste atalho, não o do Capturar...
                    recording::set_area_timelapse(Some(it.timelapse));
                    countdown::start(countdown::Target::Area(a), it.delay_sec)
                }
                None => {
                    log!("Atalhos: area {}x{} em ({}, {}) fora da tela atual.", saved.w, saved.h, saved.x, saved.y);
                    post_error(lang::tr("A área salva está fora das telas conectadas agora. Defina outra em Configurações → Área."));
                }
            },
            None => {
                SELECT_DELAY.with(|d| d.set(it.delay_sec));
                SELECT_TIMELAPSE.with(|t| t.set(it.timelapse));
                if !area_select::start(on_area_selected) {
                    post_json(json!({ "type": "capture_area_canceled" }));
                }
            }
        },
        Mode::Replay | Mode::Screenshot => {}
    }
}

/// O primeiro item de print, como se o atalho dele fosse apertado (o "Tirar print" da bandeja
/// no Linux, onde o Wayland pode recusar o atalho global). `false`: não há item de print.
pub fn trigger_screenshot() -> bool {
    match list().iter().position(|it| it.mode == Mode::Screenshot) {
        Some(i) => {
            trigger(i);
            true
        }
        None => false,
    }
}

/// O atalho de print: o monitor do mouse e a área salva saem na hora; a seleção (ou a
/// área salva que não existe ainda) congela a tela e abre a seleção.
fn take_screenshot(it: &Item) {
    if area_select::is_active() {
        return;
    }
    let dir = recording::print_dir();
    // Fora do Windows, o monitor do mouse sai da thread da tela (o `cursor_position` do Aylis).
    #[cfg(not(windows))]
    if matches!(it.target, ShotTarget::Monitor) {
        let open = it.open_viewer;
        screenshot::capture_cursor_monitor_async(move |shot| match shot {
            Some(shot) => screenshot::deliver(shot, dir, open),
            None => post_error(lang::tr("Não foi possível capturar a tela.")),
        });
        return;
    }
    let fixed = match (it.target, it.area) {
        #[cfg(windows)]
        (ShotTarget::Monitor, _) => Some(screenshot::cursor_monitor()),
        #[cfg(not(windows))]
        (ShotTarget::Monitor, _) => None,
        (ShotTarget::Area, Some(saved)) => match area::clamp_to_screen(saved) {
            Some(a) => Some(Some(a)),
            None => {
                log!("Atalhos: area do print {}x{} em ({}, {}) fora da tela atual.", saved.w, saved.h, saved.x, saved.y);
                post_error(lang::tr("A área salva do print está fora das telas conectadas agora. Defina outra em Configurações → Atalhos."));
                return;
            }
        },
        (ShotTarget::Select | ShotTarget::Area, _) => None,
    };
    if let Some(rect) = fixed {
        let Some(rect) = rect else {
            post_error(lang::tr("Não foi possível capturar a tela."));
            return;
        };
        let open = it.open_viewer;
        // No Windows a resposta é na hora; fora dele vem do Aylis (no Wayland, pelo portal).
        screenshot::capture_async(rect, move |shot| match shot {
            Some(shot) => screenshot::deliver(shot, dir, open),
            None => post_error(lang::tr("Não foi possível capturar a tela.")),
        });
        return;
    }
    // Seleção: o print é o de AGORA; a seleção só escolhe o pedaço.
    let (last_area, start_tool, open) = (it.last_area, it.start_tool.clone(), it.open_viewer);
    screenshot::capture_async(screenshot::virtual_screen(), move |frozen| match frozen {
        Some(frozen) => open_shot_editor(frozen, last_area, &start_tool, open),
        None => post_error(lang::tr("Não foi possível capturar a tela.")),
    });
}

/// A seleção do print sobre a imagem congelada `frozen` (a área de trabalho inteira).
fn open_shot_editor(frozen: screenshot::Shot, last_area: bool, start_tool: &str, open_viewer: bool) {
    if area_select::is_active() {
        return;
    }
    // O editor mostra ESTA imagem, parada (não a tela ao vivo): o que se escolhe é o que
    // estava na tela quando o atalho foi apertado. Escolhida a área, as marcas e o Copiar
    // ou Salvar esperam o usuário; a imagem final vem pronta dele.
    let (w, h) = (frozen.area.w, frozen.area.h);
    // "Abrir com a última área": a do último print, se ainda cabe nas telas de agora.
    let preset = if last_area { hotkeys::last_shot_area().and_then(area::clamp_to_screen) } else { None };
    SHOT_OPEN.with(|o| o.set(open_viewer));
    if !print_editor::start(on_shot_done, frozen.rgba, w, h, preset, start_tool) {
        log!("Atalhos: o editor do print nao abriu.");
    }
}

/// O editor do print terminou: a imagem da área, já com as marcas, vai para o arquivo
/// (com cópia) ou só para a área de transferência. `None`: cancelado.
fn on_shot_done(done: Option<print_editor::ShotDone>) {
    let Some(done) = done else { return };
    // A próxima seleção pode começar nesta área ("Abrir com a última área").
    hotkeys::set_last_shot_area(done.area);
    let shot = screenshot::Shot { area: done.area, rgba: done.rgba };
    match done.action {
        // O Salvar segue o "Abrir no visualizador" do atalho; o Salvar e abrir, sempre abre.
        print_editor::ShotAction::Save => screenshot::deliver(shot, recording::print_dir(), SHOT_OPEN.with(Cell::get)),
        print_editor::ShotAction::SaveOpen => screenshot::deliver(shot, recording::print_dir(), true),
        print_editor::ShotAction::Copy => screenshot::deliver_copy(shot),
        print_editor::ShotAction::Pin => crate::print_pin::open(shot, true),
    }
}

fn on_area_selected(area: Option<AreaRect>) {
    let delay = SELECT_DELAY.with(|d| d.take());
    let timelapse = SELECT_TIMELAPSE.with(|t| t.take());
    match area {
        Some(a) => {
            recording::set_area_timelapse(Some(timelapse));
            countdown::start(countdown::Target::Area(a), delay)
        }
        None => post_json(json!({ "type": "capture_area_canceled" })),
    }
}

pub fn do_init() {
    LOADED.with(|l| l.set(false));
    apply();
    push_state();
}

pub fn shutdown() {
    unregister_all();
}
