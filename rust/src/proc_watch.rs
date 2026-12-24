//! Detecta se algum programa de uma lista está RODANDO, para ligar/desligar o
//! buffer em memória sozinho, pelo `ProcessWatcher` do Aylis.
//!
//! O nome do executável é comparado por "contém", sem caixa: `valorant` casa com
//! `VALORANT-Win64-Shipping.exe`. O `names` do componente compara o nome inteiro, então ele
//! avisa de todos os programas e o filtro é daqui. O callback roda na thread da tela e só na
//! mudança de estado.
//!
//! Diferença deliberada para o watcher de mic: aqui a PRIMEIRA leitura também
//! dispara. "O jogo está aberto" é um ESTADO: abrir o NoOBS com o jogo já
//! rodando tem que ligar o buffer, e nada se perde ligando.
//!
//! Lista VAZIA = recurso desligado (o vigia nem liga). Aqui "vazio" não pode
//! ser "qualquer app", senão o buffer ligaria sempre.

use std::cell::{Cell, RefCell};

use aylis::controls::{processes, ProcessInfo};
use aylis::core::{ComponentId, EventValue, Ui};

use crate::{app_view, log};

/// Um jogo abrindo leva bem mais que isso.
const POLL_MS: i64 = 2000;

pub type Callback = fn(bool);

#[derive(Default)]
struct State {
    /// O filtro em uso; vazio = parado.
    apps: Vec<String>,
    /// Guardado mesmo com a lista vazia: o `update_filter` (usuário digitando a lista com o
    /// app aberto) sobe o vigia com ele.
    callback: Option<Callback>,
    /// O último estado avisado.
    last: Option<bool>,
}

thread_local! {
    /// O componente, sem form: vive com o `Ui`.
    static WATCHER: Cell<Option<ComponentId>> = const { Cell::new(None) };
    static STATE: RefCell<State> = RefCell::default();
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Divide o filtro em nomes minúsculos (aceita `,` `;` e quebras de linha).
pub(crate) fn parse_apps(filter: &str) -> Vec<String> {
    filter
        .split([',', ';', '\r', '\n'])
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect()
}

/// `name` (já minúsculo) contém algum item? Lista vazia = NÃO casa.
pub(crate) fn app_in_list(name: &str, list: &[String]) -> bool {
    list.iter().any(|w| !w.is_empty() && name.contains(w.as_str()))
}

/// Nome (minúsculo) do próprio executável — o NoOBS nunca se monitora.
pub(crate) fn own_exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

/// O processo é um dos vigiados?
fn matches(p: &ProcessInfo, wanted: &[String], own: &str) -> bool {
    let name = p.name.to_lowercase();
    name != own && app_in_list(&name, wanted)
}

/// Confere a lista de agora e avisa se o estado mudou (a primeira vez, sempre).
fn check() {
    let apps = with(|s| s.apps.clone());
    if apps.is_empty() {
        return;
    }
    let own = own_exe_name();
    let running = processes().iter().any(|p| matches(p, &apps, &own));
    let cb = with(|s| if s.last.replace(running) != Some(running) { s.callback } else { None });
    if let Some(cb) = cb {
        cb(running);
    }
}

/// O componente, criado (desligado) na primeira vez.
fn watcher(ui: &mut Ui) -> Option<ComponentId> {
    if let Some(id) = WATCHER.get() {
        return Some(id);
    }
    let id = match ui.create("ProcessWatcher", None) {
        Ok(id) => id,
        Err(e) => {
            log!("ProcWatch: sem vigia de programas ({e}).");
            return None;
        }
    };
    let _ = ui.set_prop(id, "enabled", false);
    let _ = ui.set_prop(id, "interval", POLL_MS);
    for event in ["on_start", "on_exit"] {
        ui.on(id, event, |_, _, args| {
            // Só relê a lista quando o programa interessa.
            let ours = ProcessInfo::from_args(args).is_some_and(|p| with(|s| matches(&p, &s.apps, &own_exe_name())));
            if ours {
                check();
            }
        });
    }
    WATCHER.set(Some(id));
    Some(id)
}

/// Inicia (no-op se já rodando ou com a lista vazia).
pub fn start(apps_filter: &str, callback: Callback) {
    let apps = parse_apps(apps_filter);
    let begin = with(|s| {
        s.callback = Some(callback);
        if !s.apps.is_empty() || apps.is_empty() {
            return false;
        }
        s.apps = apps;
        s.last = None;
        true
    });
    if !begin {
        return;
    }
    app_view::with_ui(|ui| {
        // Parado de novo antes de a tela chegar aqui.
        if with(|s| s.apps.is_empty()) {
            return;
        }
        if let Some(id) = watcher(ui) {
            let _ = ui.set_prop(id, "enabled", true);
        }
        check();
    });
    log!("ProcWatch: iniciado (monitorar=\"{apps_filter}\").");
}

/// Para. NÃO esquece o callback (o `update_filter` usa).
pub fn stop() {
    if with(|s| std::mem::take(&mut s.apps)).is_empty() {
        return;
    }
    app_view::with_ui(|ui| {
        // Religado (o `update_filter`): o vigia segue ligado.
        if with(|s| s.apps.is_empty()) {
            if let Some(id) = WATCHER.get() {
                let _ = ui.set_prop(id, "enabled", false);
            }
        }
    });
    log::log("ProcWatch: parado.");
}

/// Troca o filtro com o app aberto: para e sobe de novo com o callback guardado.
pub fn update_filter(apps_filter: &str) {
    stop();
    if let Some(cb) = with(|s| s.callback) {
        start(apps_filter, cb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtro_aceita_separadores_e_ignora_caixa() {
        assert_eq!(parse_apps(" Valorant ; cs2,\r\nTeams "), vec!["valorant", "cs2", "teams"]);
        assert!(parse_apps("  ,; ").is_empty());
    }

    #[test]
    fn contem_e_lista_vazia_nao_casa() {
        let l = parse_apps("valorant");
        assert!(app_in_list("valorant-win64-shipping.exe", &l));
        assert!(!app_in_list("notepad.exe", &l));
        assert!(!app_in_list("qualquer.exe", &[]));
    }

    #[test]
    fn o_proprio_noobs_nao_conta() {
        let p = |name: &str| ProcessInfo { name: name.into(), ..Default::default() };
        let l = parse_apps("noobs; valorant");
        assert!(!matches(&p("NoOBS.exe"), &l, "noobs.exe"));
        assert!(matches(&p("VALORANT-Win64-Shipping.exe"), &l, "noobs.exe"));
    }
}
