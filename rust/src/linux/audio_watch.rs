//! Aviso de aparelho de áudio ligado, desligado ou trocado, pelo servidor de som (o
//! PulseAudio, ou o PipeWire no lugar dele): uma conexão que só recebe os avisos (o
//! `subscribe`), sem consulta periódica. O Aylis lista os aparelhos, mas não avisa a mudança.
//!
//! O volume e o mudo também chegam como mudança do aparelho e não contam: só o que entra, o
//! que sai e a troca do padrão. O callback roda na thread dos avisos.

use std::ffi::CString;
use std::io::BufReader;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pulseaudio::protocol::{self, Command, Prop, Props, SubscriptionEventFacility as Facility, SubscriptionEventType as Event};

use crate::log;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceChangeKind {
    Added,
    Removed,
    DefaultChanged,
}

impl DeviceChangeKind {
    pub fn name(self) -> &'static str {
        match self {
            DeviceChangeKind::Added => "added",
            DeviceChangeKind::Removed => "removed",
            DeviceChangeKind::DefaultChanged => "defaultChanged",
        }
    }
}

pub type Callback = Arc<dyn Fn(DeviceChangeKind, &str) + Send + Sync>;

struct Watch {
    stopped: Arc<AtomicBool>,
    /// A conexão de agora: fechá-la acorda a thread.
    socket: Arc<Mutex<Option<UnixStream>>>,
}

static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// Quanto esperar para tentar de novo quando o servidor de som cai (ele reinicia sozinho).
const RETRY: Duration = Duration::from_secs(5);

/// Conecta, se apresenta e pede os avisos.
fn subscribe() -> Result<(BufReader<UnixStream>, u16), String> {
    let text = |e: protocol::ProtocolError| e.to_string();
    let path = pulseaudio::socket_path_from_env().ok_or("sem servidor de som")?;
    let stream = UnixStream::connect(path).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let mut sock = BufReader::new(stream);
    let cookie = pulseaudio::cookie_path_from_env().and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
    let auth = protocol::AuthParams { version: protocol::MAX_VERSION, supports_shm: false, supports_memfd: false, cookie };
    protocol::write_command_message(sock.get_mut(), 0, &Command::Auth(auth), protocol::MAX_VERSION).map_err(text)?;
    let (_, reply) = protocol::read_reply_message::<protocol::AuthReply>(&mut sock, protocol::MAX_VERSION).map_err(text)?;
    let version = protocol::MAX_VERSION.min(reply.version);
    let mut props = Props::new();
    props.set(Prop::ApplicationName, CString::new("NoOBS").unwrap_or_default());
    protocol::write_command_message(sock.get_mut(), 1, &Command::SetClientName(props), version).map_err(text)?;
    protocol::read_reply_message::<protocol::SetClientNameReply>(&mut sock, version).map_err(text)?;
    let mask = protocol::SubscriptionMask::SINK | protocol::SubscriptionMask::SOURCE | protocol::SubscriptionMask::SERVER;
    protocol::write_command_message(sock.get_mut(), 2, &Command::Subscribe(mask), version).map_err(text)?;
    protocol::read_ack_message(&mut sock).map_err(text)?;
    // Os avisos chegam quando chegam.
    sock.get_ref().set_read_timeout(None).map_err(|e| e.to_string())?;
    Ok((sock, version))
}

/// O que o aviso quer dizer para a lista de aparelhos; `None` não muda nada nela.
fn kind_of(facility: Facility, event: Event) -> Option<DeviceChangeKind> {
    match (facility, event) {
        (Facility::Sink | Facility::Source, Event::New) => Some(DeviceChangeKind::Added),
        (Facility::Sink | Facility::Source, Event::Removed) => Some(DeviceChangeKind::Removed),
        (Facility::Server, Event::Changed) => Some(DeviceChangeKind::DefaultChanged),
        _ => None,
    }
}

fn listen(callback: Callback, stopped: Arc<AtomicBool>, socket: Arc<Mutex<Option<UnixStream>>>) {
    let lock = || socket.lock().unwrap_or_else(|p| p.into_inner());
    let mut failed = false;
    let mut lost = false;
    while !stopped.load(Ordering::SeqCst) {
        match subscribe() {
            Ok((mut sock, version)) => {
                *lock() = sock.get_ref().try_clone().ok();
                log!("AudioWatch: monitorando a troca de aparelhos de audio.");
                failed = false;
                // O servidor voltou: os aparelhos podem ser outros.
                if std::mem::take(&mut lost) {
                    callback(DeviceChangeKind::DefaultChanged, "");
                }
                while !stopped.load(Ordering::SeqCst) {
                    let Ok((_, message)) = protocol::read_command_message(&mut sock, version) else { break };
                    let Command::SubscribeEvent(e) = message else { continue };
                    if let Some(kind) = kind_of(e.event_facility, e.event_type) {
                        callback(kind, "");
                    }
                }
                *lock() = None;
                lost = true;
            }
            Err(e) if !failed => {
                failed = true;
                log!("AudioWatch: sem os avisos do servidor de som ({e}); tentando de novo.");
            }
            Err(_) => {}
        }
        if !stopped.load(Ordering::SeqCst) {
            std::thread::sleep(RETRY);
        }
    }
}

pub fn start(callback: Callback) {
    let mut watch = WATCH.lock().unwrap_or_else(|p| p.into_inner());
    if watch.is_some() {
        return;
    }
    let stopped = Arc::new(AtomicBool::new(false));
    let socket = Arc::new(Mutex::new(None));
    let (s, k) = (stopped.clone(), socket.clone());
    match std::thread::Builder::new().name("audio-watch".into()).spawn(move || listen(callback, s, k)) {
        Ok(_) => *watch = Some(Watch { stopped, socket }),
        Err(e) => log!("AudioWatch: a thread nao abriu ({e})."),
    }
}

/// Não espera a thread: ela sai quando a conexão fecha (ou no fim da espera).
pub fn stop() {
    let Some(w) = WATCH.lock().unwrap_or_else(|p| p.into_inner()).take() else { return };
    w.stopped.store(true, Ordering::SeqCst);
    let socket = w.socket.lock().unwrap_or_else(|p| p.into_inner()).take();
    if let Some(s) = socket {
        let _ = s.shutdown(Shutdown::Both);
    }
}
