//! O codificador AV2 num processo só dele: o próprio `NoOBS.exe`, com [`ARG`], fala com quem
//! exporta pela entrada e pela saída padrão.
//!
//! O SVT-AV2 usa gigabytes e não confere várias das alocações dele: com a memória do Windows no
//! limite, escrevia no endereço 0 e derrubava o NoOBS inteiro, com o que estivesse gravando.
//! Aqui só cai a exportação, com o motivo. Fechar (ou cancelar) é matar o processo.
//!
//! A conversa: quem exporta manda os cinco números de [`Params`] e depois os quadros
//! ([`FRAME`]: o pts e os três planos sem folga entre as linhas) até o [`FINISH`]. De volta vêm
//! o [`MAGIC`] e as mensagens ([`Msg`]): o cabeçalho, os pacotes e o fim, ou um erro.

use std::ffi::c_int;
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::av2::{RawEnc, RawOut};

/// O argumento que faz do `NoOBS.exe` o codificador.
pub const ARG: &str = "--av2-encode";

/// O código de saída do processo sem memória (o `NB_EXIT_NO_MEMORY` de `rust\av2\nb_alloc.h`).
const EXIT_NO_MEMORY: i32 = 12;

/// O começo da resposta: o que vier antes na saída padrão não é da conversa.
const MAGIC: &[u8] = b"\0NoOBS-AV2\n";

const FINISH: u8 = 0;
const FRAME: u8 = 1;

const HEADER: u8 = 1;
const PACKET: u8 = 2;
const END: u8 = 3;
const ERROR: u8 = 4;
/// Parado à espera de memória (ou de volta dela): vira [`Worker::waiting`], não um [`Msg`].
const WAITING: u8 = 5;

/// Quanto espera o processo terminar depois que a conversa acaba, para saber o motivo.
const EXIT_WAIT: Duration = Duration::from_secs(10);

/// largura, altura, fps, crf e quadros entre os quadros-chave.
pub type Params = [c_int; 5];

/// Os tamanhos dos três planos (YUV 4:2:0 de 8 bits): (largura, altura) de cada um.
pub fn planes(w: c_int, h: c_int) -> [(usize, usize); 3] {
    let (w, h) = (w.max(0) as usize, h.max(0) as usize);
    let c = (w.div_ceil(2), h.div_ceil(2));
    [(w, h), c, c]
}

// ---------------------------------------------------------------------------
// Do lado do codificador
// ---------------------------------------------------------------------------

/// Este processo é o codificador? Aí faz só isso e não volta. Chamar antes de tudo no início.
pub fn run_if_asked() {
    if std::env::args().nth(1).as_deref() == Some(ARG) {
        serve();
    }
}

/// Usa `N` bytes da pilha desta thread já, para o Windows os reservar: ela cresce pedindo memória,
/// e no meio de uma falta o processo cairia.
#[inline(never)]
fn reserve_stack<const N: usize>() {
    std::hint::black_box(&mut [0u8; N]);
}

/// Atende a conversa e encerra o processo.
pub fn serve() -> ! {
    reserve_stack::<{ 512 << 10 }>();
    // Uma queda aqui é tratada por quem exporta: sem a janela de erro do Windows.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX};
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    }
    // Um erro de leitura ou escrita: quem exportava fechou ou morreu.
    if let Ok(Err(e)) = encode(&mut io::stdin().lock()) {
        let _ = send(ERROR, false, 0, e.as_bytes()).and_then(|()| io::stdout().flush());
    }
    leave(0)
}

/// Conta a quem exporta quando o codificador para à espera de memória e quando volta. Numa
/// thread: a da conversa pode ser uma das que esperam.
fn report_waiting() {
    reserve_stack::<{ 64 << 10 }>();
    let mut last = false;
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let now = RawEnc::waiting_memory();
        if now != last {
            last = now;
            if send(WAITING, now, 0, &[]).and_then(|()| io::stdout().flush()).is_err() {
                leave(0);
            }
        }
    }
}

/// Encerra sem esperar as threads do codificador.
fn leave(code: i32) -> ! {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
        let _ = TerminateProcess(GetCurrentProcess(), code as u32);
    }
    #[cfg(not(windows))]
    unsafe {
        libc::_exit(code)
    }
    #[cfg(windows)]
    std::process::exit(code)
}

/// Uma mensagem inteira (a saída fica presa até o fim dela: duas threads escrevem).
fn send(kind: u8, key: bool, pts: i64, data: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(&[kind, u8::from(key)])?;
    out.write_all(&pts.to_le_bytes())?;
    out.write_all(&(data.len() as u32).to_le_bytes())?;
    out.write_all(data)
}

/// O erro de fora é o da conversa; o de dentro, o do codificador.
fn encode(input: &mut impl Read) -> io::Result<Result<(), String>> {
    let mut p: Params = [0; 5];
    for v in &mut p {
        *v = c_int::from_le_bytes(read(input)?);
    }
    let [w, h, fps, crf, keyint] = p;
    io::stdout().write_all(MAGIC)?;
    // Antes do codificador, que fica com quase toda a memória.
    let sizes = planes(w, h);
    let mut frame = vec![0u8; sizes.iter().map(|(w, h)| w * h).sum()];
    std::thread::spawn(report_waiting);
    let mut enc = match RawEnc::open(w, h, fps, crf, keyint) {
        Ok(e) => e,
        Err(e) => return Ok(Err(e)),
    };
    send(HEADER, false, 0, enc.header())?;
    io::stdout().flush()?;
    #[cfg(test)]
    tests::opened();
    loop {
        let [kind] = read(input)?;
        let finish = kind == FINISH;
        let ok = if finish {
            enc.send(None, 0)
        } else {
            let pts = i64::from_le_bytes(read(input)?);
            input.read_exact(&mut frame)?;
            enc.send(Some((&frame, sizes)), pts)
        };
        if !ok {
            return Ok(Err(enc.last_error()));
        }
        // Sem mais quadros, até o último pacote; senão, só os prontos.
        loop {
            match enc.receive() {
                RawOut::Packet { data, pts, key } => send(PACKET, key, pts, data)?,
                RawOut::Empty if finish => std::thread::sleep(Duration::from_millis(2)),
                RawOut::Empty => break,
                RawOut::End => {
                    send(END, false, 0, &[])?;
                    io::stdout().flush()?;
                    return Ok(Ok(()));
                }
                RawOut::Failed => return Ok(Err(enc.last_error())),
            }
        }
        io::stdout().flush()?;
    }
}

fn read<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}

// ---------------------------------------------------------------------------
// Do lado de quem exporta
// ---------------------------------------------------------------------------

/// O que o processo do codificador manda.
pub enum Msg {
    Header(Vec<u8>),
    Packet { data: Vec<u8>, pts: i64, key: bool },
    End,
    Error(String),
}

/// Por que o codificador parou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fail {
    /// Faltou memória, mesmo depois de esperar por ela.
    NoMemory,
    Other(String),
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fail::NoMemory => f.write_str("faltou memoria"),
            Fail::Other(e) => f.write_str(e),
        }
    }
}

/// O que ainda vai para o processo: um quadro ou o fim.
enum Cmd {
    Frame(i64, Vec<u8>),
    Finish,
}

pub struct Worker {
    child: Child,
    /// A fila da thread que escreve: com o codificador parado à espera de memória, o pipe para, e
    /// quem exporta tem que poder cancelar.
    input: Option<SyncSender<Cmd>>,
    /// Os quadros já escritos, para usar de novo. São só estes, reservados ao abrir: sem memória,
    /// pedir outro derrubaria este processo.
    spare: Receiver<Vec<u8>>,
    pub messages: Receiver<Msg>,
    waiting: Arc<AtomicBool>,
}

/// Quantos quadros ficam entre quem exporta e o codificador.
const QUEUE: usize = 2;

/// Um passo da espera de quem exporta.
const STEP: Duration = Duration::from_millis(5);

impl Worker {
    pub fn start(params: Params) -> io::Result<Worker> {
        let size = planes(params[0], params[1]).iter().map(|(w, h)| w * h).sum();
        let (spare_tx, spare) = std::sync::mpsc::channel();
        for _ in 0..QUEUE {
            let mut b: Vec<u8> = Vec::new();
            b.try_reserve_exact(size).map_err(|_| io::ErrorKind::OutOfMemory)?;
            let _ = spare_tx.send(b);
        }
        let mut cmd = command()?;
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0);
        }
        let mut child = cmd.spawn()?;
        let (input, output) = (child.stdin.take(), child.stdout.take());
        let (tx, messages) = std::sync::mpsc::channel();
        let waiting = Arc::new(AtomicBool::new(false));
        // Lida o tempo todo: com o pipe cheio, o codificador pararia no meio.
        if let Some(output) = output {
            let waiting = waiting.clone();
            std::thread::spawn(move || {
                let mut r = io::BufReader::new(output);
                if skip_to_magic(&mut r).is_ok() {
                    while let Ok(m) = next(&mut r, &waiting) {
                        if m.is_some_and(|m| tx.send(m).is_err()) {
                            break;
                        }
                    }
                }
            });
        }
        let (cmd_tx, cmd_rx) = std::sync::mpsc::sync_channel(QUEUE + 1);
        if let Some(mut input) = input {
            std::thread::spawn(move || {
                let run = move || -> io::Result<()> {
                    input.write_all(&params.map(c_int::to_le_bytes).concat())?;
                    for c in cmd_rx {
                        match c {
                            Cmd::Frame(pts, data) => {
                                input.write_all(&[FRAME])?;
                                input.write_all(&pts.to_le_bytes())?;
                                input.write_all(&data)?;
                                let _ = spare_tx.send(data);
                            }
                            Cmd::Finish => input.write_all(&[FINISH])?,
                        }
                    }
                    Ok(())
                };
                // O processo saiu: quem exporta sabe pelas mensagens, que acabam.
                let _ = run();
            });
        }
        Ok(Worker { child, input: Some(cmd_tx), spare, messages, waiting })
    }

    /// O codificador está parado à espera de memória?
    pub fn waiting(&self) -> bool {
        self.waiting.load(Ordering::Relaxed)
    }

    /// Um quadro vazio para encher, assim que houver. `step` roda a cada passo da espera, com
    /// [`Worker::waiting`]; se ele devolve `false`, desiste. `Err(false)`: desistiu; `Err(true)`:
    /// o processo saiu.
    pub fn buffer(&mut self, step: &mut dyn FnMut(bool) -> bool) -> Result<Vec<u8>, bool> {
        loop {
            match self.spare.recv_timeout(STEP) {
                Ok(mut b) => {
                    b.clear();
                    return Ok(b);
                }
                Err(RecvTimeoutError::Disconnected) => return Err(true),
                Err(RecvTimeoutError::Timeout) if !step(self.waiting()) => return Err(false),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// Manda o quadro de [`Worker::buffer`] cheio. Nunca espera: a fila tem lugar para todos.
    pub fn send_frame(&mut self, pts: i64, frame: Vec<u8>) -> bool {
        self.input.as_ref().is_some_and(|i| i.send(Cmd::Frame(pts, frame)).is_ok())
    }

    /// Não há mais quadros (a fila tem um lugar a mais para isto).
    pub fn send_finish(&mut self) -> bool {
        self.input.as_ref().is_some_and(|i| i.send(Cmd::Finish).is_ok())
    }

    /// A conversa parou: o motivo, pela última mensagem ou pelo código de saída do processo.
    pub fn why(&mut self) -> Fail {
        self.input = None;
        let start = Instant::now();
        // O erro que ele tenha mandado antes de sair vale mais.
        loop {
            match self.messages.recv_timeout(EXIT_WAIT.saturating_sub(start.elapsed())) {
                Ok(Msg::Error(e)) => return Fail::Other(e),
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected | RecvTimeoutError::Timeout) => break,
            }
        }
        while start.elapsed() < EXIT_WAIT {
            match self.child.try_wait() {
                Ok(Some(s)) if s.code() == Some(EXIT_NO_MEMORY) => return Fail::NoMemory,
                Ok(Some(s)) => return Fail::Other(format!("o processo do codificador caiu ({s})")),
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => return Fail::Other(e.to_string()),
            }
        }
        Fail::Other("o processo do codificador parou de responder".into())
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(not(test))]
fn command() -> io::Result<Command> {
    let mut c = Command::new(std::env::current_exe()?);
    c.arg(ARG);
    Ok(c)
}

/// Nos testes o executável é o dos testes: o codificador é um teste ignorado dele
/// (`media_tests::av2::processo_do_codificador`).
#[cfg(test)]
fn command() -> io::Result<Command> {
    let mut c = Command::new(std::env::current_exe()?);
    c.args(["media_tests::av2::processo_do_codificador", "--exact", "--ignored", "--nocapture"]);
    c.env(tests::SERVE, "1");
    if let Some(mb) = tests::LIMIT_MB.get() {
        c.env(tests::LIMIT, mb.to_string()).env("NB_AV2_ALLOC_WAIT_MS", "300");
    }
    if let Some(ms) = tests::SQUEEZE_MS.get() {
        c.env(tests::SQUEEZE, ms.to_string());
    }
    Ok(c)
}

#[cfg(test)]
pub mod tests {
    use std::cell::Cell;

    /// Só com esta variável o teste do codificador atende (o `--ignored` rodado à mão, não).
    pub const SERVE: &str = "NOOBS_TEST_AV2_SERVE";
    /// O teto de memória do processo do codificador, em MB.
    pub const LIMIT: &str = "NOOBS_TEST_AV2_LIMIT_MB";
    /// Aberto o codificador, o teto vira o que ele já usa, por estes ms.
    pub const SQUEEZE: &str = "NOOBS_TEST_AV2_SQUEEZE_MS";

    thread_local! {
        /// O teto dos codificadores abertos por esta thread.
        pub static LIMIT_MB: Cell<Option<usize>> = const { Cell::new(None) };
        pub static SQUEEZE_MS: Cell<Option<u64>> = const { Cell::new(None) };
    }

    /// O teto de memória deste processo, em bytes (`usize::MAX`: nenhum).
    #[cfg(windows)]
    pub fn limit(bytes: usize) {
        use windows::Win32::System::JobObjects::*;
        use windows::Win32::System::Threading::GetCurrentProcess;
        static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        unsafe {
            let job = *JOB.get_or_init(|| {
                let job = CreateJobObjectW(None, None).unwrap();
                AssignProcessToJobObject(job, GetCurrentProcess()).unwrap();
                job.0 as usize
            });
            let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            if bytes != usize::MAX {
                l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                l.ProcessMemoryLimit = bytes;
            }
            let job = windows::Win32::Foundation::HANDLE(job as *mut _);
            SetInformationJobObject(job, JobObjectExtendedLimitInformation, &l as *const _ as *const _, size_of_val(&l) as u32).unwrap();
        }
    }

    /// O codificador abriu: aperta a memória, se o teste pediu.
    pub fn opened() {
        #[cfg(windows)]
        if let Some(ms) = std::env::var(SQUEEZE).ok().and_then(|v| v.parse().ok()) {
            use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
            use windows::Win32::System::Threading::GetCurrentProcess;
            // A thread nasce antes do aperto: depois, nem a pilha dela caberia.
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(ms));
                limit(usize::MAX);
            });
            let mut m = PROCESS_MEMORY_COUNTERS::default();
            unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size_of_val(&m) as u32).unwrap() };
            limit(m.PagefileUsage + (2 << 20));
        }
    }
}

/// Lê até o fim do [`MAGIC`].
fn skip_to_magic(r: &mut impl Read) -> io::Result<()> {
    let mut seen: Vec<u8> = Vec::new();
    while !seen.ends_with(MAGIC) {
        seen.push(read::<1>(r)?[0]);
    }
    Ok(())
}

/// A próxima mensagem; `None` = era só o aviso da espera, que vai para `waiting`.
fn next(r: &mut impl Read, waiting: &AtomicBool) -> io::Result<Option<Msg>> {
    let [kind, key] = read(r)?;
    let pts = i64::from_le_bytes(read(r)?);
    let mut data = vec![0; u32::from_le_bytes(read(r)?) as usize];
    r.read_exact(&mut data)?;
    Ok(Some(match kind {
        HEADER => Msg::Header(data),
        PACKET => Msg::Packet { data, pts, key: key != 0 },
        END => Msg::End,
        WAITING => {
            waiting.store(key != 0, Ordering::Relaxed);
            return Ok(None);
        }
        _ => Msg::Error(String::from_utf8_lossy(&data).trim().to_owned()),
    }))
}
