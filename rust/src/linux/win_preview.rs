//! Monitores para a gravação e as prévias. No Windows, `EnumDisplayDevices` e a captura GDI
//! da miniatura; aqui, a lista do Aylis (`ui.monitors()`), copiada na tela ([`update`]: quando
//! a janela nasce e a cada aviso de mudança dos monitores) para as workers lerem. A miniatura
//! ainda não existe aqui: a captura do Aylis no Wayland pergunta ao usuário pelo portal.

use std::sync::Mutex;

use crate::scene::CaptureMonitor;

static MONITORS: Mutex<Vec<MonitorInfo>> = Mutex::new(Vec::new());

/// Copia a lista de monitores do Aylis (na tela).
pub fn update(list: &[aylis::core::monitors::Monitor]) {
    let infos: Vec<MonitorInfo> = list
        .iter()
        .enumerate()
        .map(|(i, m)| MonitorInfo {
            index: i as i32,
            device_name: if m.device.is_empty() { m.device_path.clone() } else { m.device.clone() },
            friendly_name: if m.name.is_empty() { format!("Monitor {}", i + 1) } else { m.name.clone() },
            x: m.x,
            y: m.y,
            width: m.width as i32,
            height: m.height as i32,
            refresh_rate: if m.refresh_hz > 0.0 { m.refresh_hz.round() as i32 } else { 60 },
        })
        .collect();
    *MONITORS.lock().unwrap_or_else(|p| p.into_inner()) = infos;
}

#[derive(Debug, Clone, Default)]
pub struct MonitorInfo {
    pub index: i32,
    pub device_name: String,
    pub friendly_name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub refresh_rate: i32,
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    MONITORS.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// A maior taxa de atualização entre os monitores (60 sem saber).
pub fn max_monitor_refresh_rate() -> i32 {
    enumerate_monitors().iter().map(|m| m.refresh_rate).fold(60, i32::max)
}

pub fn monitors_from_win_preview() -> Vec<CaptureMonitor> {
    enumerate_monitors()
        .into_iter()
        .map(|m| CaptureMonitor { index: m.index, name: m.friendly_name, width: m.width, height: m.height, position_x: m.x, position_y: m.y })
        .collect()
}

/// A miniatura RGB do monitor (vazia: sem captura aqui ainda).
pub fn capture_monitor_rgb(_m: &MonitorInfo, _thumb_w: i32, _thumb_h: i32) -> Vec<u8> {
    Vec::new()
}
