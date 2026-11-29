//! Prioridade da captura: enquanto uma sessão roda, o NoOBS pede ao Windows para
//! vir antes dos outros processos, na GPU e na CPU.
//!
//! Sem isso, um processo que enche o 3D da GPU (o OneDrive gerando prévias dos
//! vídeos que envia, por exemplo) divide o agendador com a captura por igual, e
//! a composição, a conversão e o encoder da captura vão para o fim da fila: a
//! gravação sai com um quadro por segundo.
//!
//! - processo: classe `ABOVE_NORMAL` na CPU, sem o "modo de eficiência" do
//!   Windows 11 (EcoQoS, que segura os timers com a janela minimizada) e com
//!   prioridade de agendamento alta na GPU (`D3DKMTSetProcessSchedulingPriorityClass`);
//!   elevado e sem o agendamento por hardware (HAGS), tempo real, como o OBS;
//! - dispositivo D3D11 da captura: `IDXGIDevice::SetGPUThreadPriority`;
//! - threads de áudio e de vídeo: MMCSS ("Pro Audio" e "Capture").
//!
//! Tudo é um pedido: o que o Windows recusar vai para o log e a captura segue.
//! Referência no OBS: `libobs-d3d11/d3d11-subsystem.cpp` (`set_priority`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use windows::core::{w, Interface};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, NTSTATUS};
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, GetCurrentProcess, ProcessPowerThrottling, SetPriorityClass, SetProcessInformation, ABOVE_NORMAL_PRIORITY_CLASS,
    NORMAL_PRIORITY_CLASS, PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
    PROCESS_POWER_THROTTLING_STATE,
};

use crate::log;

// D3DKMT_SCHEDULINGPRIORITYCLASS
const GPU_CLASS_NORMAL: i32 = 2;
const GPU_CLASS_HIGH: i32 = 4;
const GPU_CLASS_REALTIME: i32 = 5;

/// Sessões vivas: a 1ª sobe a prioridade, a última devolve.
static SESSIONS: AtomicUsize = AtomicUsize::new(0);
static LOCK: Mutex<()> = Mutex::new(());

/// Enquanto existir, o processo fica com a prioridade da captura.
pub struct ProcessBoost(());

impl ProcessBoost {
    pub fn acquire() -> Self {
        let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        if SESSIONS.fetch_add(1, Ordering::SeqCst) == 0 {
            raise();
        }
        Self(())
    }
}

impl Drop for ProcessBoost {
    fn drop(&mut self) {
        let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        if SESSIONS.fetch_sub(1, Ordering::SeqCst) == 1 {
            restore();
        }
    }
}

fn raise() {
    let proc = unsafe { GetCurrentProcess() };
    let cpu = unsafe { SetPriorityClass(proc, ABOVE_NORMAL_PRIORITY_CLASS) }.map_or_else(|e| format!("recusada ({e})"), |_| "acima do normal".into());
    let eco = set_power_throttling(false).map_or_else(|e| format!("recusado ({e})"), |_| "desligado".into());
    let elevated = crate::elevate::is_process_elevated();
    let hags = hags_enabled();
    let wanted = if elevated && !hags { GPU_CLASS_REALTIME } else { GPU_CLASS_HIGH };
    let gpu = match set_gpu_class(wanted) {
        Ok(()) => gpu_class_name(wanted).to_owned(),
        // Tempo real recusado: fica com a alta.
        Err(e) if wanted == GPU_CLASS_REALTIME => match set_gpu_class(GPU_CLASS_HIGH) {
            Ok(()) => format!("alta (tempo real recusado: {e})"),
            Err(e2) => format!("recusada ({e2})"),
        },
        Err(e) => format!("recusada ({e})"),
    };
    log!("Captura: prioridade — CPU {cpu}, modo de eficiencia {eco}, GPU {gpu} (administrador: {elevated}, HAGS: {hags}).");
}

fn restore() {
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), NORMAL_PRIORITY_CLASS);
    }
    let _ = set_power_throttling(true);
    let _ = set_gpu_class(GPU_CLASS_NORMAL);
    log!("Captura: prioridade de volta ao normal.");
}

fn gpu_class_name(c: i32) -> &'static str {
    match c {
        GPU_CLASS_REALTIME => "tempo real",
        GPU_CLASS_HIGH => "alta",
        _ => "normal",
    }
}

/// `allow` = devolve ao Windows a decisão (o padrão); `false` = sem EcoQoS.
fn set_power_throttling(allow: bool) -> windows::core::Result<()> {
    let mask = PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION;
    // ControlMask 0 = o Windows decide; ControlMask com StateMask 0 = nunca limitar.
    let st = PROCESS_POWER_THROTTLING_STATE { Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION, ControlMask: if allow { 0 } else { mask }, StateMask: 0 };
    unsafe { SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &st as *const _ as *const _, std::mem::size_of_val(&st) as u32) }
}

/// `D3DKMTSetProcessSchedulingPriorityClass` (gdi32), carregada na hora: não
/// está nos bindings Win32 que o projeto usa.
fn set_gpu_class(class: i32) -> Result<(), String> {
    type SetClass = unsafe extern "system" fn(HANDLE, i32) -> NTSTATUS;
    let lib = unsafe { libloading::Library::new("gdi32.dll") }.map_err(|e| format!("gdi32: {e}"))?;
    let f: libloading::Symbol<SetClass> = unsafe { lib.get(b"D3DKMTSetProcessSchedulingPriorityClass\0") }.map_err(|e| format!("sem a função: {e}"))?;
    let st = unsafe { f(GetCurrentProcess(), class) };
    if st.0 >= 0 {
        Ok(())
    } else {
        Err(format!("NTSTATUS 0x{:08X}", st.0 as u32))
    }
}

/// Agendamento da GPU por hardware ligado (`HwSchMode` = 2)? Com ele, a classe
/// tempo real atrapalha mais do que ajuda (o OBS também não a pede).
fn hags_enabled() -> bool {
    let mut v = 0u32;
    let mut len = 4u32;
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers"), w!("HwSchMode"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut len)) };
    r == ERROR_SUCCESS && v == 2
}

/// Prioridade máxima para o dispositivo D3D11 da captura. Acima de 0 precisa do
/// privilégio de subir prioridade (administrador); sem ele, fica no 0.
pub fn boost_device(device: &ID3D11Device) {
    let Ok(dxgi) = device.cast::<IDXGIDevice>() else { return };
    let got = [7, 0].into_iter().find(|&p| unsafe { dxgi.SetGPUThreadPriority(p) }.is_ok());
    log!("Captura: prioridade do dispositivo D3D11 na GPU: {}.", got.map_or("recusada".into(), |p| p.to_string()));
}

/// Enquanto existir, a thread atual está no MMCSS com a tarefa pedida.
pub struct MmcssThread(HANDLE);

impl MmcssThread {
    /// "Pro Audio" para as threads de áudio, "Capture" para a de vídeo.
    pub fn join(task: &str) -> Option<Self> {
        let mut index = 0u32;
        let name = windows::core::HSTRING::from(task);
        match unsafe { AvSetMmThreadCharacteristicsW(&name, &mut index) } {
            Ok(h) => Some(Self(h)),
            Err(e) => {
                log!("Captura: MMCSS \"{task}\" recusado: {e}");
                None
            }
        }
    }
}

impl Drop for MmcssThread {
    fn drop(&mut self) {
        unsafe {
            let _ = AvRevertMmThreadCharacteristics(self.0);
        }
    }
}
