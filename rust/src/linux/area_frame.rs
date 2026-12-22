//! A moldura da área gravada (com a contagem). No Windows é uma janela Win32 em camadas;
//! aqui ainda não existe (no Wayland sem layer-shell nem dá para pôr por cima).

use crate::engine::AreaRect;

pub type OnChanged = fn(AreaRect, bool);

pub fn show(_area: AreaRect, _on_changed: OnChanged) {}

pub fn hide() {}

pub fn set_countdown(_n: Option<u32>) {}
