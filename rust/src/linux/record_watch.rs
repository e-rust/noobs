//! Vigia da pasta de gravações (arquivo novo, apagado ou renomeado por fora). No Windows,
//! `ReadDirectoryChangesW`; aqui ainda não há vigia (a lista atualiza ao abrir a biblioteca).

use std::sync::Arc;

pub type Callback = Arc<dyn Fn() + Send + Sync>;

pub fn start(_dir: &str, _callback: Callback) {}

pub fn stop() {}

pub fn update_dir(_new_dir: &str) {}
