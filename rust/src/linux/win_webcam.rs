//! Webcams para a gravação. No Windows, pelo DirectShow; aqui, pelas câmeras do Aylis (o
//! GStreamer, `v4l2src`). O id é o que o Aylis abre.

use crate::log;
use crate::types::Webcam;

pub fn enumerate_webcams() -> Vec<Webcam> {
    aylis::media::cameras()
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let name = if c.name.is_empty() { format!("Webcam {}", i + 1) } else { c.name };
            log!("Webcam enum: Name=\"{name}\" DeviceId=\"{}\"", c.id);
            Webcam { device_id: c.id, name, width: 1280, height: 720 }
        })
        .collect()
}
