//! As janelas da tela e as partes delas, para o print se encaixar na que está sob o mouse (o
//! Shift do editor do print, `print_editor`).
//!
//! A lista é a do instante do atalho, como a imagem congelada: depois, quem cobre a tela é o
//! próprio editor. As partes são as janelas filhas (a página do navegador, a lista de arquivos,
//! uma caixa de texto); o app que desenha tudo numa janela só não tem partes.

//!
//! Fora do Windows ainda não há lista de janelas (no Wayland nem existe): o print fica sem o
//! encaixe.

#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::mem::size_of;

#[cfg(windows)]
use windows::core::BOOL;
#[cfg(windows)]
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, RECT};
#[cfg(windows)]
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST};
#[cfg(windows)]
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
    /// Um monitor (a área de trabalho vazia), não uma janela.
    pub desktop: bool,
}

fn contains(r: AreaRect, x: i32, y: i32) -> bool {
    x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h
}

/// O pedaço de `a` dentro de `b`; `None` se for pequeno demais.
#[cfg(windows)]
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

/// A distância entre os pontos que [`gather`] olha: menos que o [`MIN_SIDE`], para nenhuma
/// parte escapar.
pub const GATHER_STEP: i32 = MIN_SIDE / 2;

fn union(a: AreaRect, b: AreaRect) -> AreaRect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    AreaRect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y }
}

/// O Shift+arrastar de `a` a `b`: a junção do que aparece dentro do retângulo entre eles,
/// como na seleção do Explorer (recolher o arrasto tira o que ficou de fora). Em cada ponto
/// vale a janela da frente, na parte `up` passos acima da menor (a roda); a área de trabalho
/// vazia não entra. `None`: só área de trabalho.
pub fn gather(list: &[SnapWindow], a: (i32, i32), b: (i32, i32), up: usize) -> Option<AreaRect> {
    let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
    let mut out: Option<AreaRect> = None;
    let mut y = y0;
    loop {
        let mut x = x0;
        loop {
            let win = list.iter().find(|w| contains(w.rect, x, y)).filter(|w| !w.desktop);
            if let Some(win) = win {
                // Sem partes, é a janela (sem montar a cadeia a cada ponto).
                let r = if win.parts.is_empty() {
                    win.rect
                } else {
                    let chain = chain_at(std::slice::from_ref(win), x, y);
                    chain.get(up).or(chain.last()).copied().unwrap_or(win.rect)
                };
                out = Some(out.map_or(r, |o| union(o, r)));
            }
            if x >= x1 {
                break;
            }
            x = (x + GATHER_STEP).min(x1);
        }
        if y >= y1 {
            break;
        }
        y = (y + GATHER_STEP).min(y1);
    }
    out
}

/// As janelas à vista agora (sem lista nesta plataforma).
#[cfg(not(windows))]
pub fn list() -> Vec<SnapWindow> {
    Vec::new()
}

#[cfg(windows)]
fn area(r: RECT) -> AreaRect {
    AreaRect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

#[cfg(windows)]
fn window_rect(h: HWND) -> Option<AreaRect> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some(area(r))
}

/// A janela como aparece: sem a sombra e, maximizada, sem a borda que sai da tela.
#[cfg(windows)]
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
#[cfg(windows)]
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
        matches!(class_name(h).as_str(), "Progman" | "WorkerW")
    }
}

/// A classe da janela (no log, no lugar do título, que pode ter dado do usuário).
#[cfg(windows)]
fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// Quantas janelas (as da frente) vão ao log a cada print.
#[cfg(windows)]
const LOGGED: usize = 12;

#[cfg(windows)]
unsafe extern "system" fn child_proc(h: HWND, lparam: LPARAM) -> BOOL {
    let win = &mut *(lparam.0 as *mut SnapWindow);
    if IsWindowVisible(h).as_bool() {
        if let Some(r) = window_rect(h).and_then(|r| clip(r, win.rect)) {
            win.parts.push(r);
        }
    }
    true.into()
}

#[cfg(windows)]
unsafe extern "system" fn window_proc(h: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<SnapWindow>);
    if ignored(h) {
        return true.into();
    }
    if let Some(rect) = visible_rect(h) {
        let mut win = SnapWindow { rect, parts: Vec::new(), desktop: false };
        let _ = EnumChildWindows(Some(h), Some(child_proc), LPARAM(&mut win as *mut SnapWindow as isize));
        if list.len() < LOGGED {
            crate::log!("Print: janela {} para o encaixe: {} {}x{} em ({}, {}), {} parte(s).", list.len() + 1, class_name(h), rect.w, rect.h, rect.x, rect.y, win.parts.len());
        }
        list.push(win);
    }
    true.into()
}

#[cfg(windows)]
unsafe extern "system" fn monitor_proc(_: HMONITOR, _: HDC, r: *mut RECT, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<SnapWindow>);
    list.push(SnapWindow { rect: area(*r), parts: Vec::new(), desktop: true });
    true.into()
}

/// As janelas à vista agora, a mais à frente primeiro, e os monitores no fim.
#[cfg(windows)]
pub fn list() -> Vec<SnapWindow> {
    let mut out: Vec<SnapWindow> = Vec::new();
    let data = LPARAM(&mut out as *mut Vec<SnapWindow> as isize);
    unsafe {
        let _ = EnumWindows(Some(window_proc), data);
        let _ = EnumDisplayMonitors(None, None, Some(monitor_proc), data);
    }
    let monitors = out.iter().filter(|w| w.desktop).count();
    crate::log!("Print: {} janela(s) e {monitors} monitor(es) para o encaixe.", out.len() - monitors);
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
        let front = SnapWindow { rect: r(0, 0, 400, 300), parts: vec![r(0, 0, 400, 299), r(0, 40, 400, 260), r(10, 50, 100, 30)], desktop: false };
        let back = SnapWindow { rect: r(-100, 0, 1000, 800), parts: vec![r(0, 0, 900, 700)], desktop: false };
        let monitor = SnapWindow { rect: r(-100, 0, 2000, 1000), parts: Vec::new(), desktop: true };
        let list = [front, back, monitor];
        assert_eq!(chain_at(&list, 20, 60), vec![r(10, 50, 100, 30), r(0, 40, 400, 260), r(0, 0, 400, 300)]);
        assert_eq!(chain_at(&list, 20, 10), vec![r(0, 0, 400, 300)], "na barra de título, a janela");
        assert_eq!(chain_at(&list, -50, 10), vec![r(-100, 0, 1000, 800)]);
        assert_eq!(chain_at(&list, 1500, 10), vec![r(-100, 0, 2000, 1000)]);
        // O arrasto: o retângulo pega o que toca, na parte do passo da roda, sem o monitor.
        assert_eq!(gather(&list, (20, 60), (20, 60), 0), Some(r(10, 50, 100, 30)));
        assert_eq!(gather(&list, (20, 60), (20, 60), 1), Some(r(0, 40, 400, 260)));
        assert_eq!(gather(&list, (20, 60), (500, 10), 0), Some(union(r(0, 0, 400, 300), r(0, 0, 900, 700))));
        assert_eq!(gather(&list, (20, 60), (500, 10), 1), Some(union(r(0, 0, 400, 300), r(-100, 0, 1000, 800))));
        assert_eq!(gather(&list, (1000, 10), (1500, 900), 0), None, "só a área de trabalho");
        assert!(chain_at(&list, 5000, 10).is_empty());
    }

    /// As janelas de verdade: todas com tamanho, com os monitores no fim.
    #[cfg(windows)]
    #[test]
    fn lista_as_janelas_e_os_monitores() {
        let l = list();
        assert!(!l.is_empty());
        assert!(l.iter().all(|w| w.rect.w >= MIN_SIDE && w.rect.h >= MIN_SIDE));
        assert!(l.last().is_some_and(|m| m.parts.is_empty()));
    }
}
