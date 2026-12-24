//! Vigia da pasta de gravações (arquivo novo, apagado ou renomeado por fora), pelo
//! `FolderWatcher` do Aylis: ele junta as rajadas e avisa na thread da tela.
//!
//! Não é recursivo: ao navegar para uma subpasta o Bridge re-aponta com [`update_dir`]. A
//! escrita num arquivo (a gravação em curso) não conta, só o que entra, sai ou muda de nome.

use std::cell::Cell;
use std::sync::{Arc, Mutex};

use aylis::controls::{FolderChangeEvent, FolderChangeKind};
use aylis::core::{ComponentId, EventValue, Ui};

use crate::{app_view, log, mainthread};

/// Roda na main thread, via `mainthread::queue`.
pub type Callback = Arc<dyn Fn() + Send + Sync>;

static CALLBACK: Mutex<Option<Callback>> = Mutex::new(None);

thread_local! {
    /// O componente, sem form: vive com o `Ui`.
    static WATCHER: Cell<Option<ComponentId>> = const { Cell::new(None) };
}

fn callback() -> std::sync::MutexGuard<'static, Option<Callback>> {
    CALLBACK.lock().unwrap_or_else(|p| p.into_inner())
}

/// O componente, criado (desligado) na primeira vez.
fn watcher(ui: &mut Ui) -> Option<ComponentId> {
    if let Some(id) = WATCHER.get() {
        return Some(id);
    }
    let id = match ui.create("FolderWatcher", None) {
        Ok(id) => id,
        Err(e) => {
            log!("RecordWatch: sem vigia da pasta ({e}).");
            return None;
        }
    };
    let _ = ui.set_prop(id, "enabled", false);
    ui.on(id, "on_change", |_, _, args| {
        let listed = FolderChangeEvent::from_args(args).is_some_and(|e| e.changes.iter().any(|c| c.kind != FolderChangeKind::Modified));
        if !listed {
            return;
        }
        // Fora do evento, e só se o vigia ainda vale (o `stop` zera o callback).
        mainthread::queue(|| {
            let cb = callback().clone();
            if let Some(cb) = cb {
                cb();
            }
        });
    });
    WATCHER.set(Some(id));
    Some(id)
}

/// Aponta para `dir`; vazio desliga.
fn point_to(dir: String) {
    app_view::with_ui(move |ui| {
        if dir.is_empty() && WATCHER.get().is_none() {
            return;
        }
        let Some(id) = watcher(ui) else { return };
        let _ = ui.set_prop(id, "enabled", false);
        if dir.is_empty() {
            return;
        }
        let _ = ui.set_prop(id, "path", dir.as_str());
        if let Err(e) = ui.set_prop(id, "enabled", true) {
            log!("RecordWatch: {dir} sem vigia ({e}).");
            return;
        }
        log!("RecordWatch: monitorando {dir}");
    });
}

pub fn start(dir: &str, cb: Callback) {
    *callback() = Some(cb);
    point_to(dir.to_owned());
}

pub fn stop() {
    *callback() = None;
    point_to(String::new());
}

/// Re-aponta para outra pasta; parado, continua parado.
pub fn update_dir(new_dir: &str) {
    if callback().is_some() {
        point_to(new_dir.to_owned());
    }
}
