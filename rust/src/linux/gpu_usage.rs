//! O uso da GPU no log do buffer: no Windows vem dos contadores de desempenho. Aqui ainda
//! não há leitura (o resumo sai vazio).

pub fn start() {}

pub fn stop() {}

/// O resumo para o log (`""`: sem leitura nesta plataforma).
pub fn sample(_own_pid: u32) -> String {
    String::new()
}
