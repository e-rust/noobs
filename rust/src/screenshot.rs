//! Print da tela (o modo `screenshot` dos atalhos).
//!
//! * [`capture`]: `BitBlt` do retângulo pedido, em pixels FÍSICOS da área de
//!   trabalho virtual (o processo é per-monitor DPI aware v2, como a seleção de
//!   área). `CAPTUREBLT` entra pra pegar as janelas em camadas (menus, dicas).
//! * A seleção na hora congela antes: o atalho tira o print da área de trabalho
//!   inteira e abre a seleção; o escolhido é RECORTADO desse print ([`Shot::crop`]).
//!   Assim sai o que estava na tela quando o atalho foi apertado, sem o escuro da
//!   seleção e com os menus abertos ainda lá.
//! * [`deliver`]: grava o PNG na pasta de gravações e copia a imagem para a área de
//!   transferência, numa thread (codificar um 4K leva centenas de ms), e avisa no fim.

#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::mem::size_of;
use std::path::{Path, PathBuf};

#[cfg(windows)]
use windows::Win32::Foundation::POINT;
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW, MonitorFromPoint, ReleaseDC, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, HDC, HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN};

use crate::engine::AreaRect;
use crate::{lang, log, mainthread};

/// Os prints na biblioteca: listados junto das gravações (miniatura, tamanho, data,
/// mover, excluir), mas sem as ações de vídeo (player, transcrever, exportar, unir).
pub const PRINT_EXTS: [&str; 1] = [".png"];

/// O arquivo é um print (pela extensão)?
pub fn is_print_file(path: &str) -> bool {
    let ext = Path::new(path).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    PRINT_EXTS.contains(&ext.as_str())
}

/// A miniatura de um print (`dest`, JPEG de `height` px de altura) para o card da biblioteca.
pub fn write_thumbnail(path: &str, dest: &Path, height: u32) -> bool {
    let Ok(img) = image::open(path) else { return false };
    let h = height.min(img.height()).max(1);
    let w = ((img.width() as u64 * h as u64) / img.height().max(1) as u64).max(1) as u32;
    let thumb = image::imageops::thumbnail(&img.to_rgb8(), w, h);
    thumb.save_with_format(dest, image::ImageFormat::Jpeg).is_ok()
}

/// Um print: RGBA 8 bits, linhas de cima pra baixo, e onde ele estava na tela.
pub struct Shot {
    pub area: AreaRect,
    pub rgba: Vec<u8>,
}

impl Shot {
    /// O pedaço `r` (coordenadas de tela) deste print; `None` se não houver interseção. (O
    /// editor do print entrega a imagem já recortada; o recorte fica para os testes.)
    #[cfg(test)]
    pub fn crop(&self, r: AreaRect) -> Option<Shot> {
        let a = self.area;
        let (l, t) = (r.x.max(a.x), r.y.max(a.y));
        let (rt, b) = ((r.x + r.w).min(a.x + a.w), (r.y + r.h).min(a.y + a.h));
        let (w, h) = (rt - l, b - t);
        if w <= 0 || h <= 0 {
            return None;
        }
        let stride = a.w as usize * 4;
        let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
        for y in 0..h as usize {
            let start = (t - a.y) as usize * stride + y * stride + (l - a.x) as usize * 4;
            rgba.extend_from_slice(&self.rgba[start..start + w as usize * 4]);
        }
        Some(Shot { area: AreaRect { x: l, y: t, w, h }, rgba })
    }
}

// Fora do Windows a área de trabalho é a soma dos monitores do Aylis, e a captura é a dele
// (`capture_async`).
/// A área de todos os monitores juntos, pela lista do Aylis (`win_preview`).
#[cfg(not(windows))]
pub fn virtual_screen() -> AreaRect {
    let mons = crate::win_preview::enumerate_monitors();
    let Some(first) = mons.first() else { return AreaRect::default() };
    let (mut l, mut t, mut r, mut b) = (first.x, first.y, first.x + first.width, first.y + first.height);
    for m in &mons[1..] {
        l = l.min(m.x);
        t = t.min(m.y);
        r = r.max(m.x + m.width);
        b = b.max(m.y + m.height);
    }
    AreaRect { x: l, y: t, w: r - l, h: b - t }
}

/// Fora do Windows, o print do monitor onde está o mouse, pelo `cursor_position` do Aylis (na
/// thread da tela). Onde o sistema não diz a posição (o Wayland, fora das janelas do app), o
/// primeiro monitor.
#[cfg(not(windows))]
pub fn capture_cursor_monitor_async(done: impl FnOnce(Option<Shot>) + 'static) {
    crate::app_view::with_ui(move |ui| {
        let index = ui.cursor_position().and_then(|c| c.monitor).unwrap_or(0);
        let rect = ui.monitors().get(index).map(|m| AreaRect { x: m.x, y: m.y, w: m.width as i32, h: m.height as i32 });
        match rect {
            Some(r) => capture_monitors(r, Box::new(done)),
            None => done(None),
        }
    });
}

/// O print de `r` (coordenadas de tela), entregue a `done` na thread da tela. No Windows sai
/// na hora (o `BitBlt`); fora dele, pelo [`capture_monitors`].
#[cfg(windows)]
pub fn capture_async(r: AreaRect, done: impl FnOnce(Option<Shot>) + 'static) {
    done(capture(r));
}

#[cfg(not(windows))]
pub fn capture_async(r: AreaRect, done: impl FnOnce(Option<Shot>) + 'static) {
    capture_monitors(r, Box::new(done));
}

/// Fora do Windows: um quadro de cada monitor que toca `r`, pelo `capture_monitor` do Aylis
/// (no X11 a janela raiz; no Wayland o portal Screenshot, que pergunta na primeira vez),
/// montados na área e recortados nela. A resposta vem quando o último monitor chega.
#[cfg(not(windows))]
fn capture_monitors(r: AreaRect, done: Box<dyn FnOnce(Option<Shot>)>) {
    use std::cell::RefCell;
    use std::rc::Rc;
    struct Pending {
        shot: Shot,
        left: usize,
        failed: bool,
        done: Option<Box<dyn FnOnce(Option<Shot>)>>,
    }
    crate::app_view::with_ui(move |ui| {
        let mons: Vec<(usize, AreaRect)> = ui
            .monitors()
            .iter()
            .enumerate()
            .map(|(i, m)| (i, AreaRect { x: m.x, y: m.y, w: m.width as i32, h: m.height as i32 }))
            .filter(|(_, a)| a.x < r.x + r.w && r.x < a.x + a.w && a.y < r.y + r.h && r.y < a.y + a.h)
            .collect();
        if r.w <= 0 || r.h <= 0 || mons.is_empty() {
            log::log("Print: nenhum monitor na area pedida.");
            done(None);
            return;
        }
        let rgba = vec![0u8; r.w as usize * r.h as usize * 4];
        let pending = Rc::new(RefCell::new(Pending { shot: Shot { area: r, rgba }, left: mons.len(), failed: false, done: Some(done) }));
        for (index, mon) in mons {
            let pending = pending.clone();
            ui.capture_monitor(index, 0, move |_ui, result| {
                let mut p = pending.borrow_mut();
                match result {
                    Ok(image) => {
                        if !blit_monitor(&mut p.shot, mon, &image) {
                            log::log(&format!("Print: o monitor {index} veio num formato que o NoOBS nao le."));
                            p.failed = true;
                        }
                    }
                    Err(e) => {
                        log::log(&format!("Print: a captura do monitor {index} falhou ({e})."));
                        p.failed = true;
                    }
                }
                p.left -= 1;
                if p.left > 0 {
                    return;
                }
                let failed = p.failed;
                let done = p.done.take();
                let shot = std::mem::replace(&mut p.shot, Shot { area: r, rgba: Vec::new() });
                drop(p);
                if let Some(done) = done {
                    done(if failed { None } else { Some(shot) });
                }
            });
        }
    });
}

/// Copia a imagem do monitor `mon` para o seu lugar em `shot` (a parte que cai dentro). Se a
/// imagem não tem o tamanho do monitor (escala), o ponto mais perto.
#[cfg(not(windows))]
fn blit_monitor(shot: &mut Shot, mon: AreaRect, image: &aylis::core::Image) -> bool {
    use aylis::core::ImageSource;
    let (iw, ih, pixels, bgra) = match image.source() {
        ImageSource::Rgba { width, height, pixels } => (*width as usize, *height as usize, pixels, false),
        ImageSource::Bgra { width, height, pixels } => (*width as usize, *height as usize, pixels, true),
        _ => return false,
    };
    if iw == 0 || ih == 0 || mon.w <= 0 || mon.h <= 0 {
        return false;
    }
    let a = shot.area;
    let (l, t) = (mon.x.max(a.x), mon.y.max(a.y));
    let (rt, b) = ((mon.x + mon.w).min(a.x + a.w), (mon.y + mon.h).min(a.y + a.h));
    for y in t..b {
        let sy = ((y - mon.y) as usize * ih / mon.h as usize).min(ih - 1);
        let row = ((y - a.y) as usize * a.w as usize) * 4;
        for x in l..rt {
            let sx = ((x - mon.x) as usize * iw / mon.w as usize).min(iw - 1);
            let s = (sy * iw + sx) * 4;
            let d = row + (x - a.x) as usize * 4;
            let px = &pixels[s..s + 4];
            let out = &mut shot.rgba[d..d + 4];
            if bgra {
                out.copy_from_slice(&[px[2], px[1], px[0], 255]);
            } else {
                out.copy_from_slice(&[px[0], px[1], px[2], 255]);
            }
        }
    }
    true
}

/// A área de trabalho virtual (todos os monitores), em pixels físicos.
#[cfg(windows)]
pub fn virtual_screen() -> AreaRect {
    unsafe {
        AreaRect {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

/// O monitor onde está o mouse (o mais perto, se ele estiver entre dois).
#[cfg(windows)]
pub fn cursor_monitor() -> Option<AreaRect> {
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p).ok()?;
        let mon = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return None;
        }
        let r = mi.rcMonitor;
        Some(AreaRect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top })
    }
}

/// Objetos GDI com liberação garantida (cada handle tem um dono).
#[cfg(windows)]
struct ScreenDc(HDC);
#[cfg(windows)]
impl Drop for ScreenDc {
    fn drop(&mut self) {
        unsafe { ReleaseDC(None, self.0) };
    }
}
#[cfg(windows)]
struct MemDc(HDC);
#[cfg(windows)]
impl Drop for MemDc {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.0);
        }
    }
}
#[cfg(windows)]
struct Gdi(HGDIOBJ);
#[cfg(windows)]
impl Drop for Gdi {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0);
        }
    }
}

/// O que está na tela em `r` agora. `None` se o GDI falhar ou a área for vazia.
#[cfg(windows)]
pub fn capture(r: AreaRect) -> Option<Shot> {
    if r.w <= 0 || r.h <= 0 {
        return None;
    }
    unsafe {
        let screen = GetDC(None);
        if screen.0.is_null() {
            return None;
        }
        let screen = ScreenDc(screen);
        let mem = CreateCompatibleDC(Some(screen.0));
        if mem.0.is_null() {
            return None;
        }
        let mem = MemDc(mem);
        // DIB 32 bpp top-down (altura negativa): as linhas já saem na ordem do PNG.
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: r.w,
                biHeight: -r.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(Some(mem.0), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let bmp = Gdi(HGDIOBJ(bmp.0));
        if bits.is_null() {
            return None;
        }
        let old = SelectObject(mem.0, bmp.0);
        let ok = BitBlt(mem.0, 0, 0, r.w, r.h, Some(screen.0), r.x, r.y, SRCCOPY | CAPTUREBLT).is_ok();
        let mut rgba = Vec::new();
        if ok {
            let px = std::slice::from_raw_parts(bits as *const u8, r.w as usize * r.h as usize * 4);
            rgba.reserve(px.len());
            for p in px.chunks_exact(4) {
                rgba.extend_from_slice(&[p[2], p[1], p[0], 255]); // BGRA → RGBA opaco
            }
        }
        SelectObject(mem.0, old); // desfaz antes de o DIB ser destruído
        ok.then_some(Shot { area: r, rgba })
    }
}

/// Grava o PNG em `dir` e copia para a área de transferência, numa thread; no fim,
/// o aviso na tela (com o nome do arquivo) ou o erro. `open`: salvo, o visualizador abre nele.
pub fn deliver(shot: Shot, dir: PathBuf, open: bool) {
    let spawned = std::thread::Builder::new().name("noobs-print".into()).spawn(move || {
        let copied = copy_to_clipboard(&shot);
        let saved = save_png(&shot, &dir);
        let (w, h) = (shot.area.w, shot.area.h);
        mainthread::queue(move || match saved {
            Ok(path) => {
                log!("Print: {w}x{h} salvo em {} (area de transferencia: {copied}, abrir: {open}).", path.display());
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let msg = if copied { lang::tr_with("{{file}} — também copiado para a área de transferência.", &[("file", &name)]) } else { name };
                crate::view::call(move |v| v.toast(&lang::tr("Print salvo"), &msg, false, 0));
                // O card na lista de gravações (com a miniatura, que chega depois).
                crate::bridge::push_print_added(&path.to_string_lossy());
                if open {
                    crate::app_viewer::open_saved(path.to_string_lossy().into_owned());
                }
            }
            Err(e) => {
                log!("Print: falhou ao salvar ({e}).");
                crate::bridge::post_error(lang::tr_with("Não foi possível salvar o print: {{error}}", &[("error", &e)]));
            }
        });
    });
    if let Err(e) = spawned {
        log!("Print: thread nao subiu ({e}).");
    }
}

/// Só copia para a área de transferência (Ctrl+C no editor do print): nenhum
/// arquivo é gravado. Na thread, como [`deliver`] (montar o DIB de um 4K leva tempo).
pub fn deliver_copy(shot: Shot) {
    let spawned = std::thread::Builder::new().name("noobs-print-copy".into()).spawn(move || {
        let copied = copy_to_clipboard(&shot);
        let (w, h) = (shot.area.w, shot.area.h);
        mainthread::queue(move || {
            log!("Print: {w}x{h} copiado sem salvar (area de transferencia: {copied}).");
            if copied {
                crate::view::call(|v| v.toast(&lang::tr("Print copiado"), &lang::tr("Copiado para a área de transferência, sem salvar arquivo."), false, 0));
            } else {
                crate::bridge::post_error(lang::tr("Não foi possível copiar o print para a área de transferência."));
            }
        });
    });
    if let Err(e) = spawned {
        log!("Print: thread nao subiu ({e}).");
    }
}

/// Copia um print já salvo para a área de transferência (Ctrl+C no visualizador). Lê o
/// PNG e monta o DIB numa thread, como [`deliver_copy`].
pub fn copy_file(path: String) {
    let spawned = std::thread::Builder::new().name("noobs-print-copy".into()).spawn(move || {
        let shot = image::open(&path).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = (rgba.width() as i32, rgba.height() as i32);
            Shot { area: AreaRect { x: 0, y: 0, w, h }, rgba: rgba.into_raw() }
        });
        let copied = shot.as_ref().is_some_and(copy_to_clipboard);
        mainthread::queue(move || {
            log!("Visualizador: {path} copiado (area de transferencia: {copied}).");
            if copied {
                crate::view::call(|v| v.toast(&lang::tr("Imagem copiada"), &lang::tr("A imagem está na área de transferência."), false, 0));
            } else {
                crate::bridge::post_error(lang::tr("Não foi possível copiar a imagem para a área de transferência."));
            }
        });
    });
    if let Err(e) = spawned {
        log!("Visualizador: thread da copia nao subiu ({e}).");
    }
}

/// `<pasta>/2026-11-10 09-15-02.png` (com ` (2)`, ` (3)`... se já existir).
fn file_path(dir: &Path) -> PathBuf {
    file_path_at(dir, &chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string())
}

pub fn file_path_at(dir: &Path, stamp: &str) -> PathBuf {
    let mut path = dir.join(format!("{stamp}.png"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stamp} ({n}).png"));
        n += 1;
    }
    path
}

fn save_png(shot: &Shot, dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = file_path(dir);
    let img = image::RgbaImage::from_raw(shot.area.w as u32, shot.area.h as u32, shot.rgba.clone()).ok_or("tamanho da imagem")?;
    img.save_with_format(&path, image::ImageFormat::Png).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// Põe a imagem na área de transferência pelo Aylis (de qualquer thread): a tela só entrega,
/// e a conversão roda na fila do Aylis, sem travar a janela. Um erro de gravação vai para o
/// log do Aylis; aqui, `false` só se a imagem não tem o tamanho que diz.
pub fn copy_to_clipboard(shot: &Shot) -> bool {
    let (w, h) = (shot.area.w.max(0) as u32, shot.area.h.max(0) as u32);
    if w == 0 || h == 0 || shot.rgba.len() != w as usize * h as usize * 4 {
        return false;
    }
    let image = aylis::core::Image::rgba(w, h, shot.rgba.clone());
    mainthread::queue(move || {
        crate::app_view::with_ui(move |ui| aylis::core::clipboard::set(ui, aylis::core::clipboard::ClipboardContent::image(image)));
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot() -> Shot {
        // 4x3 em (-2, 10): cada pixel guarda (coluna, linha) no R e no G.
        let area = AreaRect { x: -2, y: 10, w: 4, h: 3 };
        let rgba = (0..3).flat_map(|y| (0..4).flat_map(move |x| [x as u8, y as u8, 0, 255])).collect();
        Shot { area, rgba }
    }

    #[test]
    fn recorte_pega_o_pedaco_certo() {
        let c = shot().crop(AreaRect { x: -1, y: 11, w: 2, h: 2 }).unwrap();
        assert_eq!(c.area, AreaRect { x: -1, y: 11, w: 2, h: 2 });
        assert_eq!(c.rgba, vec![1, 1, 0, 255, 2, 1, 0, 255, 1, 2, 0, 255, 2, 2, 0, 255]);
    }

    #[test]
    fn recorte_fica_dentro_do_print() {
        let c = shot().crop(AreaRect { x: -10, y: 0, w: 9, h: 11 }).unwrap();
        assert_eq!(c.area, AreaRect { x: -2, y: 10, w: 1, h: 1 });
        assert!(shot().crop(AreaRect { x: 50, y: 50, w: 5, h: 5 }).is_none());
    }

    #[test]
    fn print_e_o_png() {
        assert!(is_print_file("C:\\v\\2026-11-10 09-15-02.PNG"));
        assert!(!is_print_file("C:\\v\\a.mkv"));
        assert!(!is_print_file("semextensao"));
    }

    #[test]
    fn miniatura_do_print() {
        let dir = std::env::temp_dir().join(format!("noobs_thumb_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("p.png");
        image::RgbaImage::from_pixel(1920, 1080, image::Rgba([10, 200, 30, 255])).save(&png).unwrap();
        let jpg = dir.join("p.jpg");
        assert!(write_thumbnail(&png.to_string_lossy(), &jpg, 240));
        let t = image::open(&jpg).unwrap();
        assert_eq!((t.width(), t.height()), (426, 240));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nome_nao_sobrescreve() {
        let dir = std::env::temp_dir().join(format!("noobs_print_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = file_path_at(&dir, "2026-11-10 09-15-02");
        assert!(a.to_string_lossy().ends_with("2026-11-10 09-15-02.png"));
        std::fs::write(&a, b"x").unwrap();
        let b = file_path_at(&dir, "2026-11-10 09-15-02");
        assert!(b.to_string_lossy().ends_with("2026-11-10 09-15-02 (2).png"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
