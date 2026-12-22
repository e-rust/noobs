//! Fila de trabalho para a main thread: as workers enfileiram closures que a
//! main roda na próxima volta do laço de mensagens.
//!
//! O app usa um loop Win32 puro (`GetMessage`/`DispatchMessage`), então nada
//! drena sozinho o que as workers enfileiram: `queue` guarda o closure e posta
//! `WM_APP_WAKE` na janela; o `WndProc` chama `drain`. Sem isso, toda tarefa
//! enfileirada ficaria parada até a próxima mensagem qualquer do Windows.
//!
//! Regra do projeto: motor e UI só na main thread; libav pode (e deve) rodar
//! em worker e usar `queue` para devolver o resultado.

use std::collections::VecDeque;
use std::sync::Mutex;

#[cfg(windows)]
use std::sync::atomic::{AtomicIsize, Ordering};
#[cfg(windows)]
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Mensagem privada que acorda o `GetMessage`.
#[cfg(windows)]
pub const WM_APP_WAKE: u32 = WM_APP + 1;

type Job = Box<dyn FnOnce() + Send + 'static>;

static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());
#[cfg(windows)]
static WAKE_HWND: AtomicIsize = AtomicIsize::new(0);
/// Fora do Windows não há janela oculta: o `Poster` do Aylis acorda a thread da tela, que
/// drena a fila.
#[cfg(not(windows))]
static WAKE_POSTER: std::sync::OnceLock<aylis::prelude::Poster> = std::sync::OnceLock::new();

/// Registra a janela que recebe o `WM_APP_WAKE`.
#[cfg(windows)]
pub fn set_wake_window(hwnd: HWND) {
    WAKE_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
}

/// Registra o `Poster` da tela, que acorda a main para drenar a fila.
#[cfg(not(windows))]
pub fn set_wake_poster(poster: aylis::prelude::Poster) {
    let _ = WAKE_POSTER.set(poster);
}

/// Enfileira `job` para rodar na main thread. Seguro de qualquer thread.
///
/// Closures capturam por MOVE: nada de capturar a variável de um laço por
/// referência.
pub fn queue(job: impl FnOnce() + Send + 'static) {
    QUEUE.lock().unwrap_or_else(|p| p.into_inner()).push_back(Box::new(job));
    wake();
}

#[cfg(windows)]
fn wake() {
    let hwnd = WAKE_HWND.load(Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_APP_WAKE, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(not(windows))]
fn wake() {
    if let Some(poster) = WAKE_POSTER.get() {
        poster.post(|_| drain());
    }
}

/// Roda tudo que está pendente. Só o `WndProc` chama.
pub fn drain() {
    loop {
        // Solta o lock antes de rodar: o job pode enfileirar outro.
        let job = QUEUE.lock().unwrap_or_else(|p| p.into_inner()).pop_front();
        match job {
            // Falha numa tarefa não derruba o app nem as seguintes. O hook de
            // panic já registrou o motivo no log.
            Some(job) => {
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).is_err() {
                    crate::log::log("MainThread: tarefa enfileirada falhou (ver PANIC acima) — seguindo.");
                }
            }
            None => break,
        }
    }
}
