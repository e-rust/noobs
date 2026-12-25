//! O `capture::gpu` fora do Windows: sem D3D11, a composição é na CPU. As fontes chegam
//! pela captura de tela do Aylis (BGRA na memória: X11 pelo `ximagesrc`, Wayland pelo portal +
//! PipeWire), são desenhadas num canvas BGRA e o canvas vira YUV 4:2:0 BT.709 (faixa limitada,
//! o mesmo que o conversor da GPU do Windows produz) direto no quadro do encoder.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use aylis::media::{capture_screen, CaptureCursor, CaptureHandlers, CaptureOptions, CaptureSession, CaptureTarget};

use crate::log;

/// Retângulo em pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Canvas BGRA, `width * 4` bytes por linha.
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, bgra: vec![0; width as usize * height as usize * 4] }
    }

    /// Tudo preto.
    pub fn clear(&mut self) {
        self.bgra.fill(0);
    }

    /// Desenha o pedaço `crop` da imagem `src` (BGRA, `sw * 4` por linha) no retângulo `dest`
    /// do canvas, pelo vizinho mais próximo. Destino vazio = não desenha.
    pub fn draw(&mut self, src: &[u8], sw: u32, sh: u32, crop: Rect, dest: Rect) {
        if dest.w < 1.0 || dest.h < 1.0 || crop.w < 1.0 || crop.h < 1.0 || sw == 0 || sh == 0 {
            return;
        }
        let (cw, ch) = (self.width as i64, self.height as i64);
        let x0 = (dest.x.round() as i64).clamp(0, cw);
        let x1 = ((dest.x + dest.w).round() as i64).clamp(0, cw);
        let y0 = (dest.y.round() as i64).clamp(0, ch);
        let y1 = ((dest.y + dest.h).round() as i64).clamp(0, ch);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (kx, ky) = (crop.w / dest.w, crop.h / dest.h);
        // A coluna da origem de cada coluna do destino (a mesma em toda linha).
        let cols: Vec<usize> = (x0..x1).map(|x| ((crop.x + (x as f32 + 0.5 - dest.x) * kx) as i64).clamp(0, sw as i64 - 1) as usize * 4).collect();
        let stride = sw as usize * 4;
        for y in y0..y1 {
            let sy = ((crop.y + (y as f32 + 0.5 - dest.y) * ky) as i64).clamp(0, sh as i64 - 1) as usize;
            let Some(row) = src.get(sy * stride..(sy + 1) * stride) else { continue };
            let start = (y * cw + x0) as usize * 4;
            let out = &mut self.bgra[start..start + cols.len() * 4];
            for (o, &c) in out.chunks_exact_mut(4).zip(&cols) {
                o.copy_from_slice(&row[c..c + 4]);
            }
        }
    }

    /// Escreve o canvas em YUV 4:2:0 BT.709 faixa limitada: `nv12` = Y + UV intercalado
    /// (planos 0 e 1); senão Y, U e V separados (YUV420P).
    ///
    /// # Safety
    /// Os planos têm que caber `width`×`height` (Y) e a metade disso (croma) com os passos dados.
    pub unsafe fn write_yuv(&self, planes: [*mut u8; 3], strides: [usize; 3], nv12: bool) {
        let (w, h) = (self.width as usize, self.height as usize);
        let px = |x: usize, y: usize| {
            let i = (y * w + x) * 4;
            (self.bgra[i + 2] as i32, self.bgra[i + 1] as i32, self.bgra[i] as i32)
        };
        for y in 0..h {
            let row = planes[0].add(y * strides[0]);
            for x in 0..w {
                let (r, g, b) = px(x, y);
                *row.add(x) = (((47 * r + 157 * g + 16 * b + 128) >> 8) + 16).clamp(16, 235) as u8;
            }
        }
        for cy in 0..h / 2 {
            for cx in 0..w / 2 {
                let (mut r, mut g, mut b) = (0, 0, 0);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = px(cx * 2 + dx, cy * 2 + dy);
                    r += p.0;
                    g += p.1;
                    b += p.2;
                }
                let (r, g, b) = (r / 4, g / 4, b / 4);
                let u = (((-26 * r - 87 * g + 112 * b + 128) >> 8) + 128).clamp(16, 240) as u8;
                let v = (((112 * r - 102 * g - 10 * b + 128) >> 8) + 128).clamp(16, 240) as u8;
                if nv12 {
                    let row = planes[1].add(cy * strides[1]);
                    *row.add(cx * 2) = u;
                    *row.add(cx * 2 + 1) = v;
                } else {
                    *planes[1].add(cy * strides[1] + cx) = u;
                    *planes[2].add(cy * strides[2] + cx) = v;
                }
            }
        }
    }
}

/// A imagem mais nova de uma fonte.
#[derive(Default)]
struct Image {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    fresh: bool,
}

/// Uma fonte de vídeo pela captura de tela do Aylis.
pub struct ScreenSource {
    name: String,
    latest: Arc<Mutex<Image>>,
    current: Image,
    ended: Arc<AtomicBool>,
    _session: CaptureSession,
}

/// A sessão gráfica é Wayland: o app não lê a tela direto, só pelo portal (o usuário escolhe).
pub fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|d| !d.is_empty()) || std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t.eq_ignore_ascii_case("wayland"))
}

/// A autorização do portal guardada (no Wayland o sistema só pergunta na primeira vez).
const TOKEN_KEY: &str = "linuxScreenCaptureToken";

impl ScreenSource {
    /// Um retângulo da área de trabalho. No Wayland o app não escolhe: o portal pergunta qual
    /// monitor, e o retângulo vira só o tamanho.
    pub fn desktop(name: &str, x: i32, y: i32, w: u32, h: u32, fps: u32) -> Result<Self, String> {
        let target = if is_wayland() { CaptureTarget::Choose { monitors: true, windows: false } } else { CaptureTarget::Area { x, y, width: w, height: h } };
        Self::start(name, target, fps)
    }

    /// Uma janela de outro programa pelo número dela no X11.
    pub fn window(name: &str, id: u64, fps: u32) -> Result<Self, String> {
        let target = if is_wayland() { CaptureTarget::Choose { monitors: false, windows: true } } else { CaptureTarget::Window(id) };
        Self::start(name, target, fps)
    }

    fn start(name: &str, target: CaptureTarget, fps: u32) -> Result<Self, String> {
        let portal = matches!(target, CaptureTarget::Choose { .. });
        let options = CaptureOptions {
            target,
            cursor: CaptureCursor::Embedded,
            fps,
            restore_token: if portal { crate::config::get_config_str(TOKEN_KEY, "") } else { String::new() },
            crop: None,
            changes: false,
        };
        let latest = Arc::new(Mutex::new(Image::default()));
        let ended = Arc::new(AtomicBool::new(false));
        let (l2, e2, label) = (latest.clone(), ended.clone(), name.to_owned());
        let handlers = CaptureHandlers {
            frame: Box::new(move |f: &aylis::media::CapturedFrame| {
                let mut img = l2.lock().unwrap_or_else(|p| p.into_inner());
                img.width = f.width;
                img.height = f.height;
                img.pixels.clear();
                img.pixels.extend_from_slice(f.pixels);
                img.fresh = true;
            }),
            ended: Box::new(move |err: Option<String>| {
                match err {
                    Some(e) => log!("Captura: a fonte \"{label}\" parou: {e}"),
                    None => log!("Captura: a fonte \"{label}\" acabou."),
                }
                e2.store(true, Ordering::SeqCst);
            }),
        };
        let session = capture_screen(&options, handlers)?;
        if portal && !session.restore_token().is_empty() {
            crate::config::set_config_str(TOKEN_KEY, session.restore_token());
        }
        log!("Captura: fonte \"{name}\" pelo {}", session.backend());
        Ok(Self { name: name.to_owned(), latest, current: Image::default(), ended, _session: session })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Pega a imagem mais nova, se chegou outra desde a última vez.
    pub fn poll(&mut self) {
        let mut l = self.latest.lock().unwrap_or_else(|p| p.into_inner());
        if l.fresh {
            std::mem::swap(&mut *l, &mut self.current);
            l.fresh = false;
            self.current.fresh = false;
        }
    }

    /// A última imagem: pixels BGRA e tamanho. `None` = ainda nada.
    pub fn image(&self) -> Option<(&[u8], u32, u32)> {
        let c = &self.current;
        (c.width > 0 && c.height > 0 && c.pixels.len() >= c.width as usize * c.height as usize * 4).then_some((c.pixels.as_slice(), c.width, c.height))
    }

    /// A fonte acabou (janela fechada, portal cancelado): o espaço fica preto.
    pub fn ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }
}
