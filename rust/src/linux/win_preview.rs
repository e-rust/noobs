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

/// A miniatura RGB do monitor (`thumb_w`×`thumb_h`, esticada como a do Windows), pelo
/// `capture_monitor` do Aylis (o `XGetImage` da janela raiz). Roda numa worker: o pedido vai
/// para a tela e a worker espera a imagem. No Wayland fica vazia: lá a captura passa pelo
/// portal, que perguntaria ao usuário a cada prévia.
pub fn capture_monitor_rgb(m: &MonitorInfo, thumb_w: i32, thumb_h: i32) -> Vec<u8> {
    if thumb_w <= 0 || thumb_h <= 0 || m.width <= 0 || m.height <= 0 || crate::capture::gpu::is_wayland() {
        return Vec::new();
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let index = m.index.max(0) as usize;
    crate::mainthread::queue(move || {
        crate::app_view::with_ui(move |ui| {
            ui.capture_monitor(index, thumb_w as u32, move |_ui, result| {
                let _ = tx.send(result.ok());
            });
        });
    });
    match rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(Some(image)) => stretch_rgb(&image, thumb_w as usize, thumb_h as usize),
        _ => Vec::new(),
    }
}

/// A imagem em RGB do tamanho pedido, pelo ponto mais perto.
fn stretch_rgb(image: &aylis::core::Image, tw: usize, th: usize) -> Vec<u8> {
    use aylis::core::ImageSource;
    let (iw, ih, pixels, bgra) = match image.source() {
        ImageSource::Rgba { width, height, pixels } => (*width as usize, *height as usize, pixels, false),
        ImageSource::Bgra { width, height, pixels } => (*width as usize, *height as usize, pixels, true),
        _ => return Vec::new(),
    };
    if iw == 0 || ih == 0 || pixels.len() < iw * ih * 4 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(tw * th * 3);
    for y in 0..th {
        let sy = (y * ih / th).min(ih - 1);
        for x in 0..tw {
            let sx = (x * iw / tw).min(iw - 1);
            let p = &pixels[(sy * iw + sx) * 4..][..4];
            if bgra {
                out.extend_from_slice(&[p[2], p[1], p[0]]);
            } else {
                out.extend_from_slice(&[p[0], p[1], p[2]]);
            }
        }
    }
    out
}
