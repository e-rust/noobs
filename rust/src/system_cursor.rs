//! Os cursores do esquema do Windows do usuário (Configurações → Mouse → Ponteiros, ou o
//! tamanho e a cor da Acessibilidade), em RGBA: a opção "Meus cursores do Windows" da
//! ferramenta Ponteiro do print ([`crate::pointer`]).
//!
//! O arquivo de cada cursor vem do registro (`HKCU\Control Panel\Cursors`, o mesmo que o
//! Windows usa), carregado grande ([`LOAD`] px: os `.cur` trazem vários tamanhos e o
//! `LoadImageW` pega o melhor). Sem arquivo no registro, o cursor que o Windows está usando.
//! O Aylis põe cursores nas janelas, mas não lê os do sistema: por isso a API do Windows.

use windows::core::PCWSTR;
use windows::Win32::Graphics::Gdi::{DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ};
use windows::Win32::UI::WindowsAndMessaging::{CopyImage, DestroyCursor, GetIconInfo, LoadCursorW, LoadImageW, HCURSOR, ICONINFO, IMAGE_CURSOR, LR_COPYFROMRESOURCE, LR_LOADFROMFILE};

/// O tamanho pedido ao carregar, em px: o cursor de 32 px do Windows, quatro vezes maior (fica
/// nítido aumentado no print).
pub const LOAD: i32 = 128;

/// Um cursor lido: os pixels RGBA (sem pré-multiplicar), o tamanho e o ponto quente, nos
/// pixels da imagem carregada; `nominal` é o tamanho que corresponde ao cursor de 32 px.
#[derive(Debug, Clone)]
pub struct Cursor {
    pub width: u32,
    pub height: u32,
    pub hot: (f32, f32),
    pub rgba: Vec<u8>,
    pub nominal: f32,
}

/// O cursor do esquema para o nome do registro `reg` (Arrow, Hand, IBeam...) e o id do
/// sistema `idc` (o `IDC_*`, para o que não tem arquivo). `None`: não deu para ler.
pub fn load(reg: &str, idc: u16) -> Option<Cursor> {
    // SAFETY: as chamadas recebem buffers locais; o cursor carregado do arquivo ou copiado é
    // destruído no fim (o compartilhado do `LoadCursorW`, não).
    unsafe {
        let (h, own) = match registry_path(reg).filter(|p| !p.trim().is_empty()) {
            Some(path) => {
                let w = crate::win::wide(&path);
                match LoadImageW(None, PCWSTR(w.as_ptr()), IMAGE_CURSOR, LOAD, LOAD, LR_LOADFROMFILE) {
                    Ok(h) => (HCURSOR(h.0), true),
                    Err(_) => system(idc)?,
                }
            }
            None => system(idc)?,
        };
        let out = pixels(h);
        if own {
            let _ = DestroyCursor(h);
        }
        out
    }
}

/// O cursor que o Windows está usando para `idc`, copiado grande se der.
unsafe fn system(idc: u16) -> Option<(HCURSOR, bool)> {
    // SAFETY: o `LoadCursorW` do sistema devolve um cursor compartilhado (não se destrói); a
    // cópia é nossa.
    unsafe {
        let shared = LoadCursorW(None, PCWSTR(idc as usize as *const u16)).ok()?;
        match CopyImage(windows::Win32::Foundation::HANDLE(shared.0), IMAGE_CURSOR, LOAD, LOAD, LR_COPYFROMRESOURCE) {
            Ok(h) => Some((HCURSOR(h.0), true)),
            Err(_) => Some((shared, false)),
        }
    }
}

/// O caminho do arquivo do cursor `name` no esquema do usuário (com as variáveis expandidas).
fn registry_path(name: &str) -> Option<String> {
    let key = crate::win::wide("Control Panel\\Cursors");
    let value = crate::win::wide(name);
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: o buffer e o tamanho são locais e batem.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    if r.is_err() {
        return None;
    }
    let n = (size as usize / 2).min(buf.len());
    let s = String::from_utf16_lossy(&buf[..n]);
    Some(s.trim_end_matches('\0').to_string())
}

/// Os pixels BGRA de cima para baixo de um bitmap (o de máscara, monocromático, sai em preto e
/// branco), com a largura e a altura.
unsafe fn bits(bmp: HBITMAP) -> Option<(i32, i32, Vec<u8>)> {
    // SAFETY: leitura do bitmap para um buffer do tamanho dele.
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(HGDIOBJ(bmp.0), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
            ..Default::default()
        };
        let mut out = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let lines = GetDIBits(dc, bmp, 0, h as u32, Some(out.as_mut_ptr() as *mut _), &mut bmi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        (lines != 0).then_some((w, h, out))
    }
}

/// Os pixels do cursor `h`: o colorido com o alfa dele (ou o da máscara, nos antigos sem alfa);
/// o monocromático (a máscara com o E em cima e o OU-exclusivo embaixo) em preto e branco, e o
/// que inverte a tela, preto.
unsafe fn pixels(h: HCURSOR) -> Option<Cursor> {
    // SAFETY: os bitmaps do `GetIconInfo` são nossos e saem apagados no fim.
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(windows::Win32::UI::WindowsAndMessaging::HICON(h.0), &mut info).ok()?;
        let color = if info.hbmColor.is_invalid() { None } else { bits(info.hbmColor) };
        let mask = if info.hbmMask.is_invalid() { None } else { bits(info.hbmMask) };
        for b in [info.hbmColor, info.hbmMask] {
            if !b.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(b.0));
            }
        }
        let hot = (info.xHotspot as f32, info.yHotspot as f32);
        let (w, hgt, rgba) = match (color, mask) {
            (Some((w, ht, bgra)), mask) => {
                let has_alpha = bgra.chunks_exact(4).any(|p| p[3] != 0);
                let and = mask.filter(|(mw, mh, _)| *mw == w && *mh >= ht).map(|m| m.2);
                let rgba: Vec<u8> = bgra
                    .chunks_exact(4)
                    .enumerate()
                    .flat_map(|(i, p)| {
                        let a = if has_alpha {
                            p[3]
                        } else {
                            // Sem alfa: a máscara diz o que é transparente (branco = fundo).
                            and.as_ref().map_or(255, |m| if m[i * 4] > 127 { 0 } else { 255 })
                        };
                        [p[2], p[1], p[0], a]
                    })
                    .collect();
                (w, ht, rgba)
            }
            (None, Some((w, ht2, m))) => {
                let ht = ht2 / 2;
                let half = (w * ht * 4) as usize;
                let (and, xor) = m.split_at(half);
                let rgba = and
                    .chunks_exact(4)
                    .zip(xor.chunks_exact(4))
                    .flat_map(|(a, x)| match (a[0] > 127, x[0] > 127) {
                        (true, false) => [0, 0, 0, 0],
                        (false, false) => [0, 0, 0, 255],
                        (false, true) => [255, 255, 255, 255],
                        (true, true) => [0, 0, 0, 255],
                    })
                    .collect();
                (w, ht, rgba)
            }
            (None, None) => return None,
        };
        if !rgba.chunks_exact(4).any(|p: &[u8]| p[3] != 0) {
            return None;
        }
        // Carregado no tamanho pedido: o cursor de 32 px corresponde a LOAD; o que veio menor
        // (o do sistema sem cópia), ao tamanho que veio.
        let nominal = if w >= LOAD { LOAD as f32 } else { w as f32 };
        Some(Cursor { width: w as u32, height: hgt as u32, hot, rgba, nominal })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seta do esquema do usuário sai com pixels, o ponto quente dentro dela e grande.
    #[test]
    fn le_a_seta_do_windows() {
        let c = load("Arrow", 32512).expect("a seta do Windows");
        assert_eq!(c.rgba.len(), (c.width * c.height * 4) as usize);
        assert!(c.hot.0 < c.width as f32 && c.hot.1 < c.height as f32, "{:?}", c.hot);
        assert!(c.width >= 32, "{}", c.width);
    }
}
