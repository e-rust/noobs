//! O indicador de gravação no canto da tela. No Windows é uma janela GDI+ fora da captura;
//! aqui ainda não existe (e nenhum sistema Linux tira uma janela da gravação).

use std::cell::Cell;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

pub fn parse_corner(s: &str) -> Corner {
    match s.to_ascii_lowercase().as_str() {
        "top-left" => Corner::TopLeft,
        "bottom-left" => Corner::BottomLeft,
        "bottom-right" => Corner::BottomRight,
        _ => Corner::TopRight,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Recording,
    Buffer,
}

thread_local! {
    /// O modo pedido por último (o bridge pergunta mesmo sem indicador na tela).
    static MODE: Cell<Mode> = const { Cell::new(Mode::Recording) };
}

pub fn set_fullscreen_detect(_enabled: bool) {}

pub fn set_on_click(_f: fn()) {}

/// O programa da frente está em tela cheia (sem como saber aqui: não).
pub fn fullscreen_app_active() -> bool {
    false
}

#[allow(dead_code)]
pub fn foreground_desc() -> String {
    String::new()
}

pub fn set_opacity(_pct: i32) {}

pub fn set_clickable(_clickable: bool) {}

pub fn set_paused(_paused: bool, _start: Instant) {}

pub fn show(_corner: Corner, _start: Instant, _opacity_pct: i32, mode: Mode, _max_sec: i32, _clickable: bool) {
    MODE.with(|m| m.set(mode));
}

pub fn hide() {}

pub fn is_showing() -> bool {
    false
}

pub fn current_mode() -> Mode {
    MODE.with(Cell::get)
}
