//! Quedas fora do Windows: o panic vai para o log, com a mensagem e o lugar (a pilha e o
//! minidump do `crash.rs` do Windows ainda não têm equivalente aqui).

use crate::log;

/// Liga o registro de quedas: todo panic vai para o log antes de seguir.
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let place = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        log::log(&format!("PANIC em {place} (thread {}): {msg}", thread.name().unwrap_or("?")));
        previous(info);
    }));
}

/// O app fechou direito (no Windows, a marca que a próxima abertura confere).
pub fn mark_clean_exit() {}
