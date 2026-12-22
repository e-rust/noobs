//! HTTP do atualizador e do motor local de transcrição. No Windows é o WinHTTP; aqui ainda
//! não há cliente (todo pedido volta com erro, e o app segue sem atualização nem download).

use std::sync::Mutex;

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
    pub code: u32,
    pub limit_ms: i32,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: sem HTTP nesta plataforma", self.stage)
    }
}

/// O pedido em voo, para cancelar de outra thread (aqui nunca há um).
pub struct AbortSlot(#[allow(dead_code)] Mutex<Option<usize>>);

impl AbortSlot {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub fn abort(&self) -> bool {
        false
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

fn unsupported() -> HttpError {
    HttpError { stage: "conectar", code: 0, limit_ms: 0 }
}

pub fn request(_req: &Request) -> Result<Response, HttpError> {
    Err(unsupported())
}

pub fn stream(_req: &Request, _sink: &mut dyn FnMut(u32, &[u8]) -> bool) -> Result<u32, HttpError> {
    Err(unsupported())
}
