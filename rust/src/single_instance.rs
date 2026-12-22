//! Literais da instância única. A trava e a entrega dos argumentos são do Aylis
//! (`claim_single_instance_with`, no começo do `ui::run`). Nunca duplicar estes nomes.

/// O nome da trava (o mutex): o mesmo das versões antigas, para uma barrar a outra.
pub const LOCK_NAME: &str = "NoOBS.SingleInstance.TNoOBS";

/// Classe da janela principal (`OBSUI.CLASS_NAME`); o instalador a procura.
#[cfg(windows)]
pub const CLASS_NAME: &str = "TNoOBS";
