//! A prioridade da captura fora do Windows: lá ela sobe a classe do processo, a da GPU e o
//! MMCSS; aqui as threads ficam na prioridade normal (subir exige permissão que o app não tem).

/// Guarda da prioridade do processo: aqui não muda nada.
pub struct ProcessBoost(());

impl ProcessBoost {
    pub fn acquire() -> Self {
        Self(())
    }
}

/// A thread numa tarefa do MMCSS: não existe fora do Windows.
pub struct MmcssThread(());

impl MmcssThread {
    pub fn join(_task: &str) -> Option<Self> {
        None
    }
}
