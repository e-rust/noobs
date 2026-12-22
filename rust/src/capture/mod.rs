//! Motor de captura: substituiu a libobs.
//!
//! Camadas, cada uma atrás de um trait pequeno:
//! - `clock`: relógio QPC e a grade de quadros;
//! - `gpu`: dispositivo D3D11, compositor e conversor BGRA → NV12;
//! - `video`: fontes (`VideoSource`) — WGC de monitor e de janela;
//! - `webcam`: fonte de webcam (Media Foundation);
//! - `layout`: contas de posição (área cruzando monitores, encaixe);
//! - `audio`: fontes (`AudioSource`) — WASAPI, microfone e som do sistema;
//! - `mixer`: blocos de 1024 amostras, mistura + faixas isoladas;
//! - `encode`: `VideoEncoder`/`AudioEncoder` sobre o libavcodec;
//! - `sink`: saídas (`PacketSink`) — MKV;
//! - `output`: decisões puras do buffer (fila, corte) e da pausa;
//! - `priority`: a captura antes dos outros processos (CPU, GPU, MMCSS);
//! - `router`: o gravador — gravação, buffer e trechos salvos;
//! - `pipeline`: a `Session`, que só liga as peças numa thread de vídeo.

//!
//! Fora do Windows: `gpu` é a composição na CPU com as fontes pela captura de tela do Aylis
//! (`linux/capture_cpu.rs`), o áudio vem do Aylis (`audio::AylisSource`), o encoder é só por
//! software e `priority` não muda nada. `motion`, `video` e `webcam` são só do Windows.

pub mod audio;
pub mod caps;
pub mod clock;
pub mod encode;
#[cfg(windows)]
pub mod gpu;
#[cfg(not(windows))]
#[path = "../linux/capture_cpu.rs"]
pub mod gpu;
pub mod layout;
pub mod mixer;
#[cfg(windows)]
pub mod motion;
pub mod output;
pub mod pipeline;
#[cfg(windows)]
pub mod priority;
#[cfg(not(windows))]
#[path = "../linux/capture_priority.rs"]
pub mod priority;
pub mod router;
pub mod sink;
#[cfg(windows)]
pub mod video;
#[cfg(windows)]
pub mod webcam;
