//! Aviso de aparelho de áudio ligado, desligado ou trocado. No Windows vem do
//! `IMMNotificationClient`; aqui ainda não há aviso (a lista atualiza ao abrir as telas).

use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceChangeKind {
    Added,
    Removed,
    StateChanged,
    DefaultChanged,
}

impl DeviceChangeKind {
    pub fn name(self) -> &'static str {
        match self {
            DeviceChangeKind::Added => "added",
            DeviceChangeKind::Removed => "removed",
            DeviceChangeKind::StateChanged => "stateChanged",
            DeviceChangeKind::DefaultChanged => "defaultChanged",
        }
    }
}

pub type Callback = Arc<dyn Fn(DeviceChangeKind, &str) + Send + Sync>;

pub fn start(_callback: Callback) {}

pub fn stop() {}
