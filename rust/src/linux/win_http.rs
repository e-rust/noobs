//! HTTP do atualizador e do motor local de transcrição. No Windows é o WinHTTP; aqui, o
//! provedor HTTP do Aylis (`AylisHttpProvider`, o ureq), com a mesma API bloqueante: quem
//! chama já está numa worker.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use aylis::core::providers::{HttpCancel, HttpProvider, HttpProxy, HttpRequest, HttpStreamEvent};
use aylis::providers::net::AylisHttpProvider;

#[derive(Debug, Clone, Copy)]
pub struct Timeouts {
    pub connect_ms: i32,
    pub send_ms: i32,
    /// Espera pela resposta depois do envio (e entre pedaços do corpo).
    pub receive_ms: i32,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self { connect_ms: 15_000, send_ms: 30_000, receive_ms: 60_000 }
    }
}

#[derive(Debug)]
pub struct Response {
    pub status: u32,
    pub body: Vec<u8>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

#[derive(Debug, Clone)]
pub struct HttpError {
    pub stage: &'static str,
    /// O motivo, como o provedor do Aylis contou.
    pub detail: String,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.stage, self.detail)
    }
}

/// O pedido em voo, para cancelar de outra thread.
pub struct AbortSlot(Mutex<Option<HttpCancel>>);

impl AbortSlot {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// Cancela o pedido em voo; `false` sem nenhum.
    pub fn abort(&self) -> bool {
        match self.0.lock().unwrap_or_else(|p| p.into_inner()).take() {
            Some(cancel) => {
                cancel.cancel();
                true
            }
            None => false,
        }
    }

    fn set(&self, cancel: Option<HttpCancel>) {
        *self.0.lock().unwrap_or_else(|p| p.into_inner()) = cancel;
    }
}

pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: Vec<(String, String)>,
    pub body: &'a [u8],
    pub timeouts: Timeouts,
    pub proxy: bool,
    pub abort: Option<&'a AbortSlot>,
}

impl<'a> Request<'a> {
    pub fn new(method: &'a str, url: &'a str) -> Self {
        Self { method, url, headers: Vec::new(), body: &[], timeouts: Timeouts::default(), proxy: true, abort: None }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    pub fn body(mut self, body: &'a [u8]) -> Self {
        self.body = body;
        self
    }

    pub fn timeouts(mut self, t: Timeouts) -> Self {
        self.timeouts = t;
        self
    }

    pub fn no_proxy(mut self) -> Self {
        self.proxy = false;
        self
    }

    pub fn abort_slot(mut self, slot: &'a AbortSlot) -> Self {
        self.abort = Some(slot);
        self
    }
}

fn error(stage: &'static str, detail: impl Into<String>) -> HttpError {
    HttpError { stage, detail: detail.into() }
}

/// O pedido do Aylis: o prazo de conectar, o total (conectar + mandar + esperar), os
/// redirecionamentos dos downloads (o GitHub e o Hugging Face mandam para a CDN) e o `http://`
/// do motor local, no 127.0.0.1.
fn to_aylis(req: &Request, cancel: &HttpCancel) -> HttpRequest {
    let t = req.timeouts;
    let ms = |v: i32| v.max(0) as u32;
    let mut r = HttpRequest::new(req.method, req.url);
    r.headers = req.headers.clone();
    r.body = req.body.to_vec();
    r.connect_timeout_ms = ms(t.connect_ms);
    r.timeout_ms = ms(t.connect_ms) + ms(t.send_ms) + ms(t.receive_ms);
    r.max_redirects = 10;
    r.max_response_bytes = 256 * 1024 * 1024;
    r.allow_http = true;
    r.proxy = if req.proxy { HttpProxy::System } else { HttpProxy::None };
    r.cancel = Some(cancel.clone());
    r
}

/// Pedido completo: devolve status e corpo inteiro.
pub fn request(req: &Request) -> Result<Response, HttpError> {
    let cancel = HttpCancel::new();
    if let Some(slot) = req.abort {
        slot.set(Some(cancel.clone()));
    }
    let (tx, rx) = mpsc::channel();
    AylisHttpProvider::default().send(
        to_aylis(req, &cancel),
        Box::new(move |res| {
            let _ = tx.send(res);
        }),
    );
    let res = rx.recv().unwrap_or_else(|_| Err("sem resposta".into()));
    if let Some(slot) = req.abort {
        slot.set(None);
    }
    match res {
        Ok(r) => Ok(Response { status: u32::from(r.status), body: r.body }),
        Err(e) if e == aylis::core::providers::HTTP_CANCELLED => Err(error("abort", e)),
        Err(e) => Err(error("conectar", e)),
    }
}

/// Pedido com o corpo entregue em pedaços (download grande). `sink` recebe o status HTTP e
/// devolve `false` para abortar (o erro `abort`, como no Windows). Devolve o status HTTP.
/// O `receive_ms` é o maior silêncio entre pedaços, não o prazo do download inteiro.
pub fn stream(req: &Request, sink: &mut dyn FnMut(u32, &[u8]) -> bool) -> Result<u32, HttpError> {
    let cancel = HttpCancel::new();
    if let Some(slot) = req.abort {
        slot.set(Some(cancel.clone()));
    }
    let mut r = to_aylis(req, &cancel);
    let idle_ms = req.timeouts.receive_ms.max(0) as u32;
    // Até os cabeçalhos: conectar, mandar e a primeira resposta.
    r.timeout_ms = r.connect_timeout_ms + req.timeouts.send_ms.max(0) as u32 + idle_ms;
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::sync_channel::<HttpStreamEvent>(32);
    let flag = stop.clone();
    let handle = AylisHttpProvider::default().stream(
        r,
        idle_ms,
        Box::new(move |ev| !flag.load(Ordering::SeqCst) && tx.send(ev).is_ok()),
    );
    let mut status = 0u32;
    let result = loop {
        match rx.recv() {
            Ok(HttpStreamEvent::Open { status: s, .. }) => status = u32::from(s),
            Ok(HttpStreamEvent::Data(chunk)) => {
                if !sink(status, &chunk) {
                    break Err(error("abort", "interrompido"));
                }
            }
            Ok(HttpStreamEvent::Closed { reason }) if reason.is_empty() => break Ok(status),
            Ok(HttpStreamEvent::Closed { reason }) => break Err(error(if status == 0 { "conectar" } else { "ler" }, reason)),
            Err(_) => break Ok(status),
        }
    };
    // Parar: o provedor vê o `false` no próximo evento, e soltar o `handle` fecha a conexão.
    stop.store(true, Ordering::SeqCst);
    cancel.cancel();
    drop(rx);
    drop(handle);
    if let Some(slot) = req.abort {
        slot.set(None);
    }
    result
}
