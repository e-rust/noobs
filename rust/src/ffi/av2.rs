//! AV2 (experimental) por duas DLLs opcionais, a que codifica (`noobs-av2-enc.dll`) e a que
//! decodifica (`noobs-av2-dec.dll`): sem as duas a opção não aparece na exportação; sem a
//! segunda os arquivos AV2 não abrem. O resto do app não muda.
//!
//! O FFmpeg do runtime não conhece o AV2. As DLLs (fontes em `rust\av2\`) põem o SVT-AV2
//! e o AVM atrás destas funções fixas: uma versão nova deles pede só trocar a DLL.
//! [`API_VERSION`] muda junto com as assinaturas.
//!
//! O codificador roda num processo só dele ([`super::av2_worker`]): se ele cai ou fica sem
//! memória, só a exportação falha. O decodificador roda neste.
//!
//! No arquivo o AV2 vai em MKV, na forma genérica (`V_MS/VFW/FOURCC` com o fourcc `AV02`): não
//! existe ainda um padrão de AV2 para MKV nem para MP4. Um pacote por quadro mostrado; o de
//! 2 bytes guarda só o instante de um quadro que o decodificador mostra sozinho.

use std::cell::Cell;
use std::ffi::{c_char, c_int, c_void};
use std::sync::mpsc::TryRecvError;
use std::sync::OnceLock;

use super::av2_worker::{self, Fail, Msg, Worker};
use super::ffmpeg::{self, AVCodecParameters, AVFrame, AVPacket, CodecCtx, AVERROR_EAGAIN, AVERROR_EOF, AV_CODEC_ID_NONE, AV_PIX_FMT_YUV420P};
use crate::{dll_api, log};

#[cfg(windows)]
const LIB_ENC: &str = "noobs-av2-enc.dll";
#[cfg(windows)]
const LIB_DEC: &str = "noobs-av2-dec.dll";
#[cfg(not(windows))]
const LIB_ENC: &str = "libnoobs-av2-enc.so";
#[cfg(not(windows))]
const LIB_DEC: &str = "libnoobs-av2-dec.so";

const API_VERSION: c_int = 2;

/// O nome do encoder AV2 no vocabulário do libavcodec (que não o tem): o `lib` diz "software".
pub const AV2_ENCODER: &str = "libsvtav2";
/// Fourcc `AV02`, a marca da faixa no arquivo.
pub const AV2_TAG: u32 = u32::from_le_bytes(*b"AV02");

/// Um quadro (ou pacote) que a DLL recusou.
const ERR_AV2: c_int = -1;

dll_api! {
    pub struct EncApi;
    fn nb_av2_api() -> c_int;
    fn nb_av2_version() -> *const c_char;
    fn nb_av2_last_error() -> *const c_char;
    fn nb_av2_enc_open(width: c_int, height: c_int, fps: c_int, crf: c_int, keyint: c_int) -> *mut c_void;
    fn nb_av2_enc_header(h: *mut c_void, data: *mut *const u8, size: *mut c_int) -> c_int;
    fn nb_av2_enc_send(h: *mut c_void, planes: *const *const u8, strides: *const c_int, pts: i64) -> c_int;
    fn nb_av2_enc_receive(h: *mut c_void, data: *mut *const u8, size: *mut c_int, pts: *mut i64, key: *mut c_int) -> c_int;
    fn nb_av2_enc_close(h: *mut c_void);
    fn nb_av2_enc_waiting() -> c_int;
}

dll_api! {
    pub struct DecApi;
    fn nb_av2_api() -> c_int;
    fn nb_av2_version() -> *const c_char;
    fn nb_av2_dec_open(threads: c_int) -> *mut c_void;
    fn nb_av2_dec_reset(h: *mut c_void) -> c_int;
    fn nb_av2_dec_send(h: *mut c_void, data: *const u8, size: c_int, pts: i64) -> c_int;
    fn nb_av2_dec_receive(h: *mut c_void, planes: *mut *const u8, strides: *mut c_int, w: *mut c_int, ht: *mut c_int, pts: *mut i64) -> c_int;
    fn nb_av2_dec_close(h: *mut c_void);
}

/// Abre uma das DLLs e confere a interface. `None` = não está ali (ou é de outra versão).
fn load<T>(name: &str, bind: unsafe fn(libloading::Library) -> Result<T, libloading::Error>, about: fn(&T) -> (c_int, String)) -> Option<T> {
    let a = match unsafe { bind(ffmpeg::open(name).ok()?) } {
        Ok(a) => a,
        Err(e) => {
            log!("AV2: {name} sem uma função esperada ({e}); ignorada.");
            return None;
        }
    };
    let (v, about) = about(&a);
    if v != API_VERSION {
        log!("AV2: {name} tem a interface {v} e este NoOBS usa a {API_VERSION}; ignorada.");
        return None;
    }
    log!("AV2 (experimental): {name}, {about}.");
    Some(a)
}

/// As DLLs são carregadas no primeiro uso.
fn enc_api() -> Option<&'static EncApi> {
    static API: OnceLock<Option<EncApi>> = OnceLock::new();
    API.get_or_init(|| load(LIB_ENC, EncApi::load, |a| unsafe { ((a.nb_av2_api)(), super::cstr_to_string((a.nb_av2_version)())) })).as_ref()
}

fn dec_api() -> Option<&'static DecApi> {
    static API: OnceLock<Option<DecApi>> = OnceLock::new();
    API.get_or_init(|| load(LIB_DEC, DecApi::load, |a| unsafe { ((a.nb_av2_api)(), super::cstr_to_string((a.nb_av2_version)())) })).as_ref()
}

/// Dá para exportar em AV2? Exige as duas: um arquivo que nem o NoOBS abre não serve.
pub fn available() -> bool {
    enc_api().is_some() && dec_api().is_some()
}

/// A faixa é AV2 (gravada por [`mark_stream`])?
pub fn is_av2(par: &AVCodecParameters) -> bool {
    par.codec_id == AV_CODEC_ID_NONE && par.codec_tag == AV2_TAG
}

/// Descreve a faixa de saída como AV2, com o cabeçalho da sequência no CodecPrivate.
///
/// # Safety
/// `par` é o `codecpar` de um stream de saída, antes do cabeçalho do arquivo.
pub unsafe fn mark_stream(par: &mut AVCodecParameters, width: c_int, height: c_int, header: &[u8]) -> bool {
    /// `AV_INPUT_BUFFER_PADDING_SIZE`
    const PADDING: usize = 64;
    let Ok(a) = ffmpeg::api() else { return false };
    par.codec_type = ffmpeg::AVMEDIA_TYPE_VIDEO;
    par.codec_id = AV_CODEC_ID_NONE;
    par.codec_tag = AV2_TAG;
    par.format = AV_PIX_FMT_YUV420P;
    par.width = width;
    par.height = height;
    // Do alocador do FFmpeg: é ele quem libera.
    let p = (a.util.av_mallocz)(header.len() + PADDING) as *mut u8;
    if p.is_null() {
        return false;
    }
    std::ptr::copy_nonoverlapping(header.as_ptr(), p, header.len());
    par.extradata = p;
    par.extradata_size = header.len() as c_int;
    true
}

// ---------------------------------------------------------------------------
// Codificador
// ---------------------------------------------------------------------------

/// O que o codificador tem para entregar.
pub enum Av2Out {
    Packet { data: Vec<u8>, pts: i64, key: bool },
    /// Nada pronto agora (ele segura dezenas de quadros).
    Empty,
    End,
    Failed,
}

/// O codificador, rodando num processo só dele ([`super::av2_worker`]).
pub struct Av2Enc {
    worker: Worker,
    header: Vec<u8>,
    planes: [(usize, usize); 3],
    ended: bool,
    fail: Option<Fail>,
}

impl Av2Enc {
    /// `crf`: 0 (melhor) a 255. `keyint`: quadros entre os quadros-chave.
    pub fn open(width: c_int, height: c_int, fps: c_int, crf: c_int, keyint: c_int) -> Result<Self, Fail> {
        let mut worker = Worker::start([width, height, fps, crf, keyint]).map_err(|e| match e.kind() {
            std::io::ErrorKind::OutOfMemory => Fail::NoMemory,
            _ => Fail::Other(e.to_string()),
        })?;
        match worker.messages.recv() {
            Ok(Msg::Header(header)) => Ok(Self { worker, header, planes: av2_worker::planes(width, height), ended: false, fail: None }),
            Ok(Msg::Error(e)) => Err(Fail::Other(e)),
            _ => Err(worker.why()),
        }
    }

    /// O cabeçalho da sequência.
    pub fn header(&self) -> &[u8] {
        &self.header
    }

    /// O codificador está parado à espera de memória?
    pub fn waiting_memory(&self) -> bool {
        self.worker.waiting()
    }

    /// Entrega um quadro YUV420P (copiado). `None` = acabou. Espera lugar na fila chamando `step`
    /// (com [`Av2Enc::waiting_memory`]); `false` dele desiste, e aí não há [`Av2Enc::fail`].
    pub fn send(&mut self, frame: Option<&AVFrame>, pts: i64, step: &mut dyn FnMut(bool) -> bool) -> bool {
        let ok = match frame {
            Some(f) => {
                let mut data = match self.worker.buffer(step) {
                    Ok(b) => b,
                    Err(gone) => {
                        if gone {
                            self.failed();
                        }
                        return false;
                    }
                };
                for (k, (w, h)) in self.planes.into_iter().enumerate() {
                    for y in 0..h as isize {
                        // SAFETY: um quadro YUV420P do tamanho com que o codificador abriu.
                        let row = unsafe { std::slice::from_raw_parts(f.data[k].offset(y * f.linesize[k] as isize), w) };
                        data.extend_from_slice(row);
                    }
                }
                self.worker.send_frame(pts, data)
            }
            None => self.worker.send_finish(),
        };
        if !ok {
            self.failed();
        }
        ok
    }

    /// O próximo pacote pronto; nunca espera.
    pub fn receive(&mut self) -> Av2Out {
        if self.ended {
            return Av2Out::End;
        }
        match self.worker.messages.try_recv() {
            Ok(Msg::Packet { data, pts, key }) => Av2Out::Packet { data, pts, key },
            Err(TryRecvError::Empty) => Av2Out::Empty,
            Ok(Msg::End) => {
                self.ended = true;
                Av2Out::End
            }
            Ok(Msg::Error(e)) => {
                self.fail.get_or_insert(Fail::Other(e));
                Av2Out::Failed
            }
            Ok(Msg::Header(_)) | Err(TryRecvError::Disconnected) => {
                self.failed();
                Av2Out::Failed
            }
        }
    }

    fn failed(&mut self) {
        if self.fail.is_none() {
            self.fail = Some(self.worker.why());
        }
    }

    /// Por que parou, se parou.
    pub fn fail(&self) -> Option<&Fail> {
        self.fail.as_ref()
    }
}

/// O que o codificador da DLL tem para entregar.
pub enum RawOut<'a> {
    Packet { data: &'a [u8], pts: i64, key: bool },
    Empty,
    End,
    Failed,
}

/// O codificador da DLL, neste processo. Só no do codificador: sem memória, a DLL encerra o
/// processo em que está.
pub struct RawEnc {
    a: &'static EncApi,
    h: *mut c_void,
}

impl RawEnc {
    /// O codificador deste processo está parado à espera de memória?
    pub fn waiting_memory() -> bool {
        enc_api().is_some_and(|a| unsafe { (a.nb_av2_enc_waiting)() } != 0)
    }

    pub fn open(width: c_int, height: c_int, fps: c_int, crf: c_int, keyint: c_int) -> Result<Self, String> {
        let a = enc_api().ok_or_else(|| format!("{LIB_ENC} ausente"))?;
        let h = unsafe { (a.nb_av2_enc_open)(width, height, fps, crf, keyint) };
        if h.is_null() {
            return Err(unsafe { super::cstr_to_string((a.nb_av2_last_error)()) }.trim().to_owned());
        }
        Ok(Self { a, h })
    }

    /// O cabeçalho da sequência.
    pub fn header(&self) -> &[u8] {
        let (mut p, mut n) = (std::ptr::null(), 0);
        unsafe {
            (self.a.nb_av2_enc_header)(self.h, &mut p, &mut n);
            if p.is_null() { &[] } else { std::slice::from_raw_parts(p, n.max(0) as usize) }
        }
    }

    /// Entrega um quadro (copiado): os três planos seguidos, sem folga, e o tamanho de cada um.
    /// `None` = acabou.
    pub fn send(&mut self, frame: Option<(&[u8], [(usize, usize); 3])>, pts: i64) -> bool {
        let r = match frame {
            Some((data, sizes)) => {
                let (mut planes, mut strides, mut rest) = ([std::ptr::null(); 3], [0; 3], data);
                for (k, (w, h)) in sizes.into_iter().enumerate() {
                    let (plane, after) = rest.split_at(w * h);
                    (planes[k], strides[k], rest) = (plane.as_ptr(), w as c_int, after);
                }
                unsafe { (self.a.nb_av2_enc_send)(self.h, planes.as_ptr(), strides.as_ptr(), pts) }
            }
            None => unsafe { (self.a.nb_av2_enc_send)(self.h, std::ptr::null(), std::ptr::null(), 0) },
        };
        r == 0
    }

    /// O próximo pacote pronto; nunca espera.
    pub fn receive(&mut self) -> RawOut<'_> {
        let (mut p, mut n, mut pts, mut key) = (std::ptr::null(), 0, 0i64, 0);
        match unsafe { (self.a.nb_av2_enc_receive)(self.h, &mut p, &mut n, &mut pts, &mut key) } {
            1 if !p.is_null() => RawOut::Packet { data: unsafe { std::slice::from_raw_parts(p, n.max(0) as usize) }, pts, key: key != 0 },
            0 => RawOut::Empty,
            2 => RawOut::End,
            _ => RawOut::Failed,
        }
    }

    pub fn last_error(&self) -> String {
        unsafe { super::cstr_to_string((self.a.nb_av2_last_error)()) }.trim().to_owned()
    }
}

impl Drop for RawEnc {
    fn drop(&mut self) {
        unsafe { (self.a.nb_av2_enc_close)(self.h) }
    }
}

// ---------------------------------------------------------------------------
// Decodificador
// ---------------------------------------------------------------------------

pub struct Av2Dec {
    a: &'static DecApi,
    h: *mut c_void,
    draining: Cell<bool>,
}

impl Av2Dec {
    fn open(threads_auto: bool) -> Option<Self> {
        let a = dec_api()?;
        let threads = if threads_auto { std::thread::available_parallelism().map_or(1, |n| n.get()) } else { 1 };
        let h = unsafe { (a.nb_av2_dec_open)(threads as c_int) };
        (!h.is_null()).then_some(Self { a, h, draining: Cell::new(false) })
    }

    fn receive(&self, frame: *mut AVFrame) -> c_int {
        let Ok(ff) = ffmpeg::api() else { return ERR_AV2 };
        let (mut planes, mut strides) = ([std::ptr::null::<u8>(); 3], [0; 3]);
        let (mut w, mut h, mut pts) = (0, 0, 0i64);
        unsafe {
            if (self.a.nb_av2_dec_receive)(self.h, planes.as_mut_ptr(), strides.as_mut_ptr(), &mut w, &mut h, &mut pts) != 1 {
                return if self.draining.get() { AVERROR_EOF } else { AVERROR_EAGAIN };
            }
            (ff.util.av_frame_unref)(frame);
            let f = &mut *frame;
            f.format = AV_PIX_FMT_YUV420P;
            f.width = w;
            f.height = h;
            let r = (ff.util.av_frame_get_buffer)(frame, 0);
            if r < 0 {
                return r;
            }
            for k in 0..3 {
                let (pw, ph) = if k == 0 { (w, h) } else { ((w + 1) / 2, (h + 1) / 2) };
                for y in 0..ph as isize {
                    std::ptr::copy_nonoverlapping(planes[k].offset(y * strides[k] as isize), f.data[k].offset(y * f.linesize[k] as isize), pw as usize);
                }
            }
            f.pts = pts;
            f.pkt_dts = pts;
        }
        0
    }
}

impl Drop for Av2Dec {
    fn drop(&mut self) {
        unsafe { (self.a.nb_av2_dec_close)(self.h) }
    }
}

/// O decoder de VÍDEO de um arquivo: o do libavcodec ou o AV2 da DLL, com o mesmo contrato
/// (`send_packet`/`receive_frame`/`flush_buffers`, com os códigos de erro do FFmpeg).
pub enum VideoDec {
    Ffmpeg(CodecCtx),
    Av2(Av2Dec),
}

impl VideoDec {
    /// Abre o decoder de software da faixa. `None` = nenhum serve.
    pub fn open(par: &AVCodecParameters, threads_auto: bool) -> Option<Self> {
        if is_av2(par) {
            Av2Dec::open(threads_auto).map(Self::Av2)
        } else {
            CodecCtx::open_decoder_for(par, threads_auto).map(Self::Ffmpeg)
        }
    }

    /// Um pacote do arquivo; nulo = acabou (entra no modo dreno).
    pub fn send(&self, pkt: *const AVPacket) -> c_int {
        match self {
            Self::Ffmpeg(c) => match ffmpeg::api() {
                Ok(a) => unsafe { (a.codec.avcodec_send_packet)(c.ptr(), pkt) },
                Err(_) => ERR_AV2,
            },
            Self::Av2(d) => unsafe {
                match pkt.as_ref() {
                    Some(p) => (d.a.nb_av2_dec_send)(d.h, p.data, p.size, p.pts),
                    None => {
                        d.draining.set(true);
                        (d.a.nb_av2_dec_send)(d.h, std::ptr::null(), 0, 0)
                    }
                }
            },
        }
    }

    /// O próximo quadro pronto em `frame`.
    pub fn receive(&self, frame: *mut AVFrame) -> c_int {
        match self {
            Self::Ffmpeg(c) => match ffmpeg::api() {
                Ok(a) => unsafe { (a.codec.avcodec_receive_frame)(c.ptr(), frame) },
                Err(_) => ERR_AV2,
            },
            Self::Av2(d) => d.receive(frame),
        }
    }

    /// Esquece o que decodificou: obrigatório depois de um salto no arquivo.
    pub fn flush(&self) {
        match self {
            Self::Ffmpeg(c) => {
                if let Ok(a) = ffmpeg::api() {
                    unsafe { (a.codec.avcodec_flush_buffers)(c.ptr()) }
                }
            }
            Self::Av2(d) => {
                d.draining.set(false);
                if unsafe { (d.a.nb_av2_dec_reset)(d.h) } != 0 {
                    log!("AV2: o decodificador nao reabriu depois do salto.");
                }
            }
        }
    }
}
