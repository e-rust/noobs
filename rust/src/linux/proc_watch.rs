//! Detecta se algum programa de uma lista está RODANDO, para ligar e desligar o buffer em
//! memória sozinho. No Windows, pelo ToolHelp; aqui, pela lista de processos do Aylis (o
//! `/proc`). As mesmas regras: a cada 2 s, o nome do executável "contém" um item do filtro, sem
//! caixa; a PRIMEIRA leitura também dispara (o jogo já aberto liga o buffer); lista vazia =
//! recurso desligado. O callback roda na thread do vigia e só na mudança.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::log;

const POLL: Duration = Duration::from_millis(2000);
const SLICE: Duration = Duration::from_millis(100);

pub type Callback = fn(bool);

struct Watcher {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

static WATCHER: Mutex<Option<Watcher>> = Mutex::new(None);
/// Guardado antes das saídas antecipadas do `start`: o `update_filter` sobe o vigia com ele.
static CALLBACK: Mutex<Option<Callback>> = Mutex::new(None);

fn poll_running(wanted: &[String], own: &str) -> bool {
    !wanted.is_empty()
        && aylis::controls::processes().into_iter().any(|p| {
            let name = p.name.to_lowercase();
            name != own && app_in_list(&name, wanted)
        })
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

/// Inicia (no-op se já rodando ou com a lista vazia).
pub fn start(apps_filter: &str, callback: Callback) {
    *CALLBACK.lock().unwrap_or_else(|p| p.into_inner()) = Some(callback);
    let mut w = WATCHER.lock().unwrap_or_else(|p| p.into_inner());
    if w.is_some() {
        return;
    }
    let apps = parse_apps(apps_filter);
    if apps.is_empty() {
        return;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let handle = std::thread::spawn(move || {
        let own = own_exe_name();
        let mut last: Option<bool> = None;
        while !stop2.load(Ordering::SeqCst) {
            let running = poll_running(&apps, &own);
            // A primeira leitura também dispara.
            if last != Some(running) {
                last = Some(running);
                callback(running);
            }
            let mut slept = Duration::ZERO;
            while slept < POLL && !stop2.load(Ordering::SeqCst) {
                std::thread::sleep(SLICE);
                slept += SLICE;
            }
        }
    });
    *w = Some(Watcher { stop, handle });
    log!("ProcWatch: iniciado (monitorar=\"{apps_filter}\").");
}

/// Para e espera a thread. Não esquece o callback (o `update_filter` usa).
pub fn stop() {
    let w = WATCHER.lock().unwrap_or_else(|p| p.into_inner()).take();
    if let Some(w) = w {
        w.stop.store(true, Ordering::SeqCst);
        let _ = w.handle.join();
        log::log("ProcWatch: parado.");
    }
}

/// Troca o filtro com o app aberto: para e sobe de novo com o callback guardado.
pub fn update_filter(apps_filter: &str) {
    let cb = *CALLBACK.lock().unwrap_or_else(|p| p.into_inner());
    stop();
    if let Some(cb) = cb {
        start(apps_filter, cb);
    }
}
