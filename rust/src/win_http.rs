//! HTTP do atualizador e do motor local de transcrição (o download dele e os pedidos ao
//! servidor em 127.0.0.1), pelo provedor HTTP do Aylis (o ureq), numa API bloqueante: quem
//! chama já está numa worker. O nome do módulo é do tempo do WinHTTP.
//!
//! Segue redirecionamentos (GitHub e HuggingFace respondem 302 para a CDN) e usa o proxy do
//! sistema, exceto com `proxy = false` (127.0.0.1). Os certificados são conferidos pelo
//! sistema (o `system_roots` do projeto), como o WinHTTP fazia.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use aylis::core::providers::{HttpCancel, HttpProvider, HttpProxy, HttpRequest, HttpStreamEvent};
use aylis::providers::net::{http_blocking, AylisHttpProvider, HttpErrorKind};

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

/// Falha de transporte (nem chegou resposta): conexão recusada, tempo esgotado,
/// cancelamento (`stage` = `abort`).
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

    /// Cancela o pedido em voo, se houver. `true` = havia.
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
    /// Usa o proxy do sistema. `false` para 127.0.0.1.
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
/// redirecionamentos dos downloads e o `http://` do motor local, no 127.0.0.1.
fn to_aylis(req: &Request, cancel: &HttpCancel) -> HttpRequest {
    let t = req.timeouts;
    let ms = |v: i32| v.max(0) as u32;
    let mut r = HttpRequest::new(req.method, req.url);
    r.headers = req.headers.clone();
    r.body = req.body.to_vec();
    r.connect_timeout_ms = ms(t.connect_ms);
    r.timeout_ms = ms(t.connect_ms).saturating_add(ms(t.send_ms)).saturating_add(ms(t.receive_ms));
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
    let res = http_blocking(to_aylis(req, &cancel));
    if let Some(slot) = req.abort {
        slot.set(None);
    }
    match res {
        Ok(r) => Ok(Response { status: u32::from(r.status), body: r.body }),
        Err(e) if e.kind == HttpErrorKind::Cancelled => Err(error("abort", e)),
        Err(e) => Err(error("conectar", e)),
    }
}

/// Pedido com o corpo entregue em pedaços (download grande). `sink` recebe o status HTTP (já
/// conhecido quando o primeiro pedaço chega: dá para não gravar corpo de erro) e devolve
/// `false` para abortar (o erro `abort`). Devolve o status HTTP. O `receive_ms` é o maior
/// silêncio entre pedaços, não o prazo do download inteiro.
pub fn stream(req: &Request, sink: &mut dyn FnMut(u32, &[u8]) -> bool) -> Result<u32, HttpError> {
    let cancel = HttpCancel::new();
    if let Some(slot) = req.abort {
        slot.set(Some(cancel.clone()));
    }
    // O `timeout_ms` vale até os cabeçalhos: conectar, mandar e a primeira resposta.
    let r = to_aylis(req, &cancel);
    let idle_ms = req.timeouts.receive_ms.max(0) as u32;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    /// Um servidor de um pedido só: espera `delay` e responde `body`.
    fn serve(delay: Duration, status: &'static str, body: Vec<u8>) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/x?a=1", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            std::thread::sleep(delay);
            let _ = write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = s.write_all(&body);
        });
        url
    }

    fn short(receive_ms: i32) -> Timeouts {
        Timeouts { connect_ms: 300, send_ms: 300, receive_ms }
    }

    /// Um bloco lento do motor local: a resposta demora mais que os outros prazos.
    #[test]
    fn espera_a_resposta_lenta() {
        let url = serve(Duration::from_millis(1500), "200 OK", b"pronto".to_vec());
        let r = request(&Request::new("GET", &url).no_proxy().timeouts(short(10_000))).unwrap();
        assert_eq!((r.status, r.text().as_str()), (200, "pronto"));
    }

    #[test]
    fn status_de_erro_e_resposta_e_o_prazo_e_erro() {
        let url = serve(Duration::ZERO, "503 Service Unavailable", b"cheio".to_vec());
        let r = request(&Request::new("GET", &url).no_proxy()).unwrap();
        assert_eq!((r.status, r.text().as_str()), (503, "cheio"));
        let url = serve(Duration::from_secs(5), "200 OK", Vec::new());
        let t = Instant::now();
        assert!(request(&Request::new("GET", &url).no_proxy().timeouts(short(300))).is_err());
        assert!(t.elapsed() < Duration::from_secs(4));
    }

    /// O cancelamento de outra thread devolve o pedido na hora.
    #[test]
    fn cancelar_responde_na_hora() {
        static SLOT: AbortSlot = AbortSlot::new();
        let url = serve(Duration::from_secs(5), "200 OK", Vec::new());
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(400));
            assert!(SLOT.abort());
        });
        let t = Instant::now();
        let e = request(&Request::new("GET", &url).no_proxy().abort_slot(&SLOT)).unwrap_err();
        assert_eq!(e.stage, "abort");
        assert!(t.elapsed() < Duration::from_secs(3));
        assert!(!SLOT.abort());
    }

    #[test]
    fn em_pedacos_entrega_tudo_e_para_quando_pedem() {
        let data: Vec<u8> = (0..300_000u32).map(|i| i as u8).collect();
        let url = serve(Duration::ZERO, "206 Partial Content", data.clone());
        let mut got = Vec::new();
        let status = stream(&Request::new("GET", &url).no_proxy(), &mut |s, c| {
            assert_eq!(s, 206);
            got.extend_from_slice(c);
            true
        });
        assert_eq!(status.unwrap(), 206);
        assert!(got == data);
        let url = serve(Duration::ZERO, "200 OK", data);
        let e = stream(&Request::new("GET", &url).no_proxy(), &mut |_, _| false).unwrap_err();
        assert_eq!(e.stage, "abort");
    }
}
