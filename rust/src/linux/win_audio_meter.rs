//! Aparelhos de áudio, medidores e mudo. No Windows, pelo WASAPI; aqui, pelo áudio do Aylis
//! (o aylis-media: o cpal com o PulseAudio, que o PipeWire também atende).
//!
//! * a lista: as entradas (`input_devices`, sem os loopbacks) e as saídas (`output_devices`),
//!   com o id do sistema, que é o mesmo que a gravação abre;
//! * o medidor: um `AudioInput` aberto por aparelho (o microfone, ou o monitor da saída pelo
//!   `loopback:<id>`), com o nível dele. Abrir bloqueia: só no rebuild, que roda em worker
//!   (`enumerate_audio_devices`); `read_peak_levels` (a main, a cada 100 ms) só lê;
//! * o mudo do aparelho o PulseAudio não diz por aqui: a lista de mudos fica vazia ("não sei").

use std::sync::Mutex;

use aylis::media::capture::AudioInput;

use crate::log;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Input,
    Output,
}

#[derive(Debug, Clone)]
pub struct AudioDeviceInfo {
    pub device_id: String,
    pub name: String,
    pub kind: DeviceKind,
    pub is_default: bool,
    pub is_bluetooth: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AudioLevel {
    pub device_id: String,
    #[allow(dead_code)]
    pub peak: f32,
    pub left: f32,
    pub right: f32,
    pub channels: i32,
}

#[derive(Debug, Clone)]
pub struct AudioMute {
    pub device_id: String,
    pub muted: bool,
}

pub type MicOpenPolicy = fn(&str) -> bool;

struct Entry {
    info: AudioDeviceInfo,
    /// O que mede o nível (fechado: o microfone que a política solta).
    meter: Option<AudioInput>,
}

struct State {
    cache: Vec<Entry>,
    /// A lista já foi montada (vazia de verdade é diferente de "ainda não montei").
    built: bool,
    mic_open_policy: Option<MicOpenPolicy>,
}

static STATE: Mutex<State> = Mutex::new(State { cache: Vec::new(), built: false, mic_open_policy: None });

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|p| p.into_inner())
}

pub fn init_audio() {}

pub fn done_audio() {
    let mut st = lock();
    st.cache.clear();
    st.built = false;
}

pub fn set_mic_open_policy(policy: MicOpenPolicy) {
    lock().mic_open_policy = Some(policy);
}

/// O que o aparelho abre para medir: o microfone pelo id; a saída, pelo monitor dela.
fn meter_device(info: &AudioDeviceInfo) -> String {
    match info.kind {
        DeviceKind::Input => info.device_id.clone(),
        DeviceKind::Output => format!("{}{}", aylis::media::capture::LOOPBACK_PREFIX, info.device_id),
    }
}

fn open_meter(info: &AudioDeviceInfo) -> Option<AudioInput> {
    match AudioInput::open(&meter_device(info)) {
        Ok(m) => Some(m),
        Err(e) => {
            log!("AudioMeter: \"{}\" nao abriu para o medidor ({e}).", info.name);
            None
        }
    }
}

fn is_bluetooth(id: &str, name: &str) -> bool {
    let id = id.to_lowercase();
    id.contains("bluez") || id.contains("bluetooth") || name.to_lowercase().contains("bluetooth")
}

/// Monta a lista e abre os medidores. Bloqueia (abre os aparelhos): worker.
fn rebuild(st: &mut State) {
    st.cache.clear();
    let policy = st.mic_open_policy;
    for d in aylis::media::input_devices().into_iter().filter(|d| !d.is_loopback) {
        let info = AudioDeviceInfo { is_bluetooth: is_bluetooth(&d.id, &d.name), device_id: d.id, name: d.name, kind: DeviceKind::Input, is_default: d.is_default };
        let meter = if policy.map(|p| p(&info.name)).unwrap_or(true) { open_meter(&info) } else { None };
        st.cache.push(Entry { info, meter });
    }
    for d in aylis::media::output_devices() {
        let info = AudioDeviceInfo { is_bluetooth: is_bluetooth(&d.id, &d.name), device_id: d.id, name: d.name, kind: DeviceKind::Output, is_default: d.is_default };
        let meter = open_meter(&info);
        st.cache.push(Entry { info, meter });
    }
    st.built = true;
    log!("AudioMeter: {} aparelho(s) de audio.", st.cache.len());
}

/// Lista (e monta, se ainda não montou) os aparelhos. Pode bloquear — worker.
pub fn enumerate_audio_devices() -> Vec<AudioDeviceInfo> {
    let mut st = lock();
    if !st.built {
        rebuild(&mut st);
    }
    st.cache.iter().map(|e| e.info.clone()).collect()
}

/// O nome do aparelho pelo id (da lista; sem ele, o próprio id).
pub fn resolve_device_name(device_id_str: &str) -> String {
    if device_id_str.is_empty() {
        return String::new();
    }
    if let Some(e) = lock().cache.iter().find(|e| e.info.device_id == device_id_str) {
        return e.info.name.clone();
    }
    aylis::media::input_devices()
        .into_iter()
        .map(|d| (d.id, d.name))
        .chain(aylis::media::output_devices().into_iter().map(|d| (d.id, d.name)))
        .find(|(id, _)| id == device_id_str)
        .map(|(_, name)| name)
        .unwrap_or_else(|| device_id_str.to_owned())
}

/// Re-enumera do zero (um aparelho entrou ou saiu); a lista volta na próxima
/// `enumerate_audio_devices`.
pub fn refresh_audio_devices() {
    let mut st = lock();
    st.cache.clear();
    st.built = false;
}

/// Reaplica a política aos microfones da lista: solta os que deixaram de ser ativos e reabre os
/// que voltaram.
pub fn apply_mic_open_policy() {
    let mut st = lock();
    let policy = st.mic_open_policy;
    for e in st.cache.iter_mut().filter(|e| e.info.kind == DeviceKind::Input) {
        let want = policy.map(|p| p(&e.info.name)).unwrap_or(true);
        if want && e.meter.is_none() {
            e.meter = open_meter(&e.info);
        } else if !want && e.meter.take().is_some() {
            log!("AudioMeter: mic \"{}\" liberado (inativo ou medidores fora da tela).", e.info.name);
        }
    }
}

/// O nível de cada aparelho com o medidor aberto (o Aylis dá um nível só: igual nos dois lados).
pub fn read_peak_levels() -> Vec<AudioLevel> {
    let st = lock();
    st.cache
        .iter()
        .filter_map(|e| {
            let m = e.meter.as_ref()?;
            let peak = m.level();
            let channels = m.format().1.max(1) as i32;
            Some(AudioLevel { device_id: e.info.device_id.clone(), peak, left: peak, right: peak, channels })
        })
        .collect()
}

/// O mudo do aparelho: o PulseAudio não diz por aqui, e "ausente" é "não sei".
pub fn read_input_mutes() -> Vec<AudioMute> {
    Vec::new()
}
