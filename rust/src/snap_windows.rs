//! As janelas da tela e as partes delas, para o print se encaixar na que está sob o mouse (o
//! Ctrl do editor do print, `print_editor`).
//!
//! A lista é a do instante do atalho, como a imagem congelada: depois, quem cobre a tela é o
//! próprio editor. As partes são as janelas filhas (a página do navegador, a lista de arquivos,
//! uma caixa de texto); o app que desenha tudo numa janela só não tem partes.

use std::ffi::c_void;
use std::mem::size_of;

use windows::core::BOOL;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetLayeredWindowAttributes, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindowVisible, IsZoomed, GWL_EXSTYLE,
    LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA, WS_EX_LAYERED, WS_EX_TRANSPARENT,
};

use crate::engine::AreaRect;

/// Menor lado de uma janela ou parte que vale escolher.
const MIN_SIDE: i32 = 16;

/// Uma janela (ou um monitor, para a área de trabalho vazia) e as partes dela, em coordenadas
/// de tela.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapWindow {
    pub rect: AreaRect,
    pub parts: Vec<AreaRect>,
}

fn contains(r: AreaRect, x: i32, y: i32) -> bool {
    x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h
}

/// O pedaço de `a` dentro de `b`; `None` se for pequeno demais.
fn clip(a: AreaRect, b: AreaRect) -> Option<AreaRect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (w, h) = ((a.x + a.w).min(b.x + b.w) - x, (a.y + a.h).min(b.y + b.h) - y);
    (w >= MIN_SIDE && h >= MIN_SIDE).then_some(AreaRect { x, y, w, h })
}

/// Quase o mesmo retângulo (uma filha que cobre a mãe inteira não é outra escolha).
fn same(a: AreaRect, b: AreaRect) -> bool {
    [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h].iter().all(|d| d.abs() <= 2)
}

/// O que há sob o ponto, da menor parte até a janela inteira: só a janela mais à frente conta.
pub fn chain_at(list: &[SnapWindow], x: i32, y: i32) -> Vec<AreaRect> {
    let Some(win) = list.iter().find(|w| contains(w.rect, x, y)) else { return Vec::new() };
    let mut parts: Vec<AreaRect> = win.parts.iter().copied().filter(|r| contains(*r, x, y) && !same(*r, win.rect)).collect();
    parts.sort_by_key(|r| i64::from(r.w) * i64::from(r.h));
    parts.dedup_by(|a, b| same(*a, *b));
    parts.push(win.rect);
    parts
}

fn area(r: RECT) -> AreaRect {
    AreaRect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

fn window_rect(h: HWND) -> Option<AreaRect> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some(area(r))
}

/// A janela como aparece: sem a sombra e, maximizada, sem a borda que sai da tela.
fn visible_rect(h: HWND) -> Option<AreaRect> {
    let mut r = RECT::default();
    let frame = unsafe { DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut c_void, size_of::<RECT>() as u32) }.is_ok();
    let rect = if frame { area(r) } else { window_rect(h)? };
    if !unsafe { IsZoomed(h) }.as_bool() {
        return clip(rect, rect);
    }
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let ok = unsafe { GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi) }.as_bool();
    clip(rect, if ok { area(mi.rcWork) } else { rect })
}

/// Janela que o usuário não vê ou que o mouse atravessa (outra área de trabalho, sobreposições
/// transparentes), e o fundo da área de trabalho (ali valem os monitores).
fn ignored(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return true;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut c_void, 4).is_ok() && cloaked != 0 {
            return true;
        }
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TRANSPARENT.0 != 0 {
            return true;
        }
        if ex & WS_EX_LAYERED.0 != 0 {
            let (mut key, mut alpha, mut flags) = (COLORREF(0), 255u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
            if GetLayeredWindowAttributes(h, Some(&mut key), Some(&mut alpha), Some(&mut flags)).is_ok() && flags.contains(LWA_ALPHA) && alpha == 0 {
                return true;
            }
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(h, &mut buf) as usize;
        matches!(String::from_utf16_lossy(&buf[..n]).as_str(), "Progman" | "WorkerW")
    }
}

unsafe extern "system" fn child_proc(h: HWND, lparam: LPARAM) -> BOOL {
    let win = &mut *(lparam.0 as *mut SnapWindow);
    if IsWindowVisible(h).as_bool() {
        if let Some(r) = window_rect(h).and_then(|r| clip(r, win.rect)) {
            win.parts.push(r);
        }
    }
    true.into()
}

unsafe extern "system" fn window_proc(h: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<SnapWindow>);
    if ignored(h) {
        return true.into();
    }
    if let Some(rect) = visible_rect(h) {
        let mut win = SnapWindow { rect, parts: Vec::new() };
        let _ = EnumChildWindows(Some(h), Some(child_proc), LPARAM(&mut win as *mut SnapWindow as isize));
        list.push(win);
    }
    true.into()
}

unsafe extern "system" fn monitor_proc(_: HMONITOR, _: HDC, r: *mut RECT, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<SnapWindow>);
    list.push(SnapWindow { rect: area(*r), parts: Vec::new() });
    true.into()
}

/// As janelas à vista agora, a mais à frente primeiro, e os monitores no fim.
pub fn list() -> Vec<SnapWindow> {
    let mut out: Vec<SnapWindow> = Vec::new();
    let data = LPARAM(&mut out as *mut Vec<SnapWindow> as isize);
    unsafe {
        let _ = EnumWindows(Some(window_proc), data);
        let _ = EnumDisplayMonitors(None, None, Some(monitor_proc), data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> AreaRect {
        AreaRect { x, y, w, h }
    }

    /// A janela da frente ganha; dentro dela, da menor parte até a janela. Uma parte que cobre
    /// a janela inteira não vira outra escolha.
    #[test]
    fn da_menor_parte_ate_a_janela_da_frente() {
        let front = SnapWindow { rect: r(0, 0, 400, 300), parts: vec![r(0, 0, 400, 299), r(0, 40, 400, 260), r(10, 50, 100, 30)] };
        let back = SnapWindow { rect: r(-100, 0, 1000, 800), parts: vec![r(0, 0, 900, 700)] };
        let list = [front, back];
        assert_eq!(chain_at(&list, 20, 60), vec![r(10, 50, 100, 30), r(0, 40, 400, 260), r(0, 0, 400, 300)]);
        assert_eq!(chain_at(&list, 20, 10), vec![r(0, 0, 400, 300)], "na barra de título, a janela");
        assert_eq!(chain_at(&list, -50, 10), vec![r(-100, 0, 1000, 800)]);
        assert!(chain_at(&list, 5000, 10).is_empty());
    }

    /// As janelas de verdade: todas com tamanho, com os monitores no fim.
    #[test]
    fn lista_as_janelas_e_os_monitores() {
        let l = list();
        assert!(!l.is_empty());
        assert!(l.iter().all(|w| w.rect.w >= MIN_SIDE && w.rect.h >= MIN_SIDE));
        assert!(l.last().is_some_and(|m| m.parts.is_empty()));
    }
}
