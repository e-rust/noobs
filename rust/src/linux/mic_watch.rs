//! A gravação automática quando outro programa abre o microfone. No Windows, pelas sessões
//! de captura do WASAPI; aqui, pelo `MicrophoneWatch` do Aylis (o PulseAudio, que o PipeWire
//! também atende): a lista de quem grava chega a cada mudança, sem consulta periódica.
//!
//! As mesmas regras do Windows: a primeira lista é a linha de base e não dispara (uma chamada
//! já em curso ao abrir o NoOBS não é gravada); o próprio NoOBS (pelo nome do executável) não
//! conta; filtro vazio = qualquer programa, menos as exceções. O callback roda na thread dos
//! avisos e só na transição.

use std::sync::Mutex;

use aylis::media::{MicrophoneUser, MicrophoneWatch};

use crate::log;
use crate::proc_watch::{app_in_list, own_exe_name, parse_apps};

pub type Callback = fn(bool);

static WATCHER: Mutex<Option<MicrophoneWatch>> = Mutex::new(None);

/// Algum programa (fora o NoOBS) que casa com o filtro grava do microfone.
fn in_use(users: &[MicrophoneUser], wanted: &[String], except: &[String], own_name: &str) -> bool {
    users.iter().any(|u| {
        let names = [u.binary.to_lowercase(), u.name.to_lowercase()];
        if names.iter().any(|n| !n.is_empty() && n == own_name) {
            return false;
        }
        if wanted.is_empty() {
            !names.iter().any(|n| !n.is_empty() && app_in_list(n, except))
        } else {
            names.iter().any(|n| !n.is_empty() && app_in_list(n, wanted))
        }
    })
}

/// Inicia (no-op se já rodando).
pub fn start(apps_filter: &str, except_filter: &str, callback: Callback) {
    let mut w = WATCHER.lock().unwrap_or_else(|p| p.into_inner());
    if w.is_some() {
        return;
    }
    let (apps, except) = (parse_apps(apps_filter), parse_apps(except_filter));
    // O nome sem a extensão: no Linux o executável não tem `.exe`.
    let own_name = own_exe_name().trim_end_matches(".exe").to_owned();
    let last: Mutex<Option<bool>> = Mutex::new(None);
    let changed = move |users: Vec<MicrophoneUser>| {
        let now = in_use(&users, &apps, &except, &own_name);
        let mut last = last.lock().unwrap_or_else(|p| p.into_inner());
        match *last {
            // Linha de base: não dispara.
            None => *last = Some(now),
            Some(prev) if prev != now => {
                *last = Some(now);
                callback(now);
            }
            _ => {}
        }
    };
    match MicrophoneWatch::start(Box::new(changed)) {
        Ok(watch) => {
            *w = Some(watch);
            log!("MicWatch: iniciado (monitorar=\"{apps_filter}\" excecoes=\"{except_filter}\").");
        }
        Err(e) => log!("MicWatch: nao iniciou ({e})."),
    }
}

pub fn stop() {
    if WATCHER.lock().unwrap_or_else(|p| p.into_inner()).take().is_some() {
        log::log("MicWatch: parado.");
    }
}

pub fn is_running() -> bool {
    WATCHER.lock().unwrap_or_else(|p| p.into_inner()).is_some()
}
