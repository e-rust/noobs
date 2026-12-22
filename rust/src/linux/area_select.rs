//! A seleção de área por cima da tela. No Windows é uma janela Win32 em camadas; aqui ainda
//! não existe (pedir a área não abre nada e diz no log). Os ganchos de teste são os mesmos.

use crate::engine::AreaRect;
use crate::log;

pub const MIN_SIZE: i32 = 32;

pub type OnSelected = fn(Option<AreaRect>);

pub fn is_active() -> bool {
    #[cfg(test)]
    if TEST_PENDING.with(|p| p.get().is_some()) {
        return true;
    }
    crate::print_editor::is_active()
}

#[cfg(test)]
thread_local! {
    static TEST_PENDING: std::cell::Cell<Option<OnSelected>> = const { std::cell::Cell::new(None) };
}

/// Teste: termina a seleção aberta como se o usuário tivesse arrastado
/// (`Some`) ou apertado Esc (`None`). `false` se não havia seleção aberta.
#[cfg(test)]
pub fn test_finish(result: Option<AreaRect>) -> bool {
    match TEST_PENDING.with(|p| p.take()) {
        Some(cb) => {
            cb(result);
            true
        }
        None => false,
    }
}

pub fn start(on_selected: OnSelected) -> bool {
    start_with_hint(on_selected, "Arraste para escolher a área que será gravada  •  Esc cancela")
}

pub fn start_with_hint(on_selected: OnSelected, hint_key: &'static str) -> bool {
    if is_active() {
        return false;
    }
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("area_select:{hint_key}"));
        TEST_PENDING.with(|p| p.set(Some(on_selected)));
        return true;
    }
    #[allow(unreachable_code)]
    {
        let _ = (on_selected, hint_key);
        log::log("AreaSelect: a selecao de area ainda nao existe nesta plataforma.");
        false
    }
}
