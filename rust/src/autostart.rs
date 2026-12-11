//! Entrada do NoOBS no auto-start do Windows.
//!
//! Comando registrado em `HKCU\...\Run`: `"<exe>" /autostart`. O flag é só um
//! MARCADOR de origem ("fui lançado pelo logon"): bandeja ou janela visível é
//! decidido em runtime pelo `closeToTray`.
//!
//! Quem decide se a entrada existe é o INSTALADOR. O app só lê
//! (toggle da UI e menu da bandeja) e escreve quando o USUÁRIO troca. No boot, só
//! [`repair`]: a entrada que o usuário ligou e aponta para um exe que não existe mais.
//!
//! Gravar confere o resultado: o que o Windows recusou, ou o que ficou diferente do pedido
//! (um antivírus que apaga a entrada, o Gerenciador de Tarefas que a mantém desligada),
//! volta como erro com o motivo, para a interface mostrar.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_QUERY_VALUE, KEY_SET_VALUE, REG_BINARY, REG_SZ,
};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

use crate::{lang, log};

const AUTORUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Win10/11: o Gerenciador de Tarefas > Inicializar guarda aqui o
/// ligado/desligado em paralelo ao Run. Entrada no Run marcada como desligada
/// aqui NÃO roda no logon.
const APPROVED_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const REG_VALUE: PCWSTR = w!("NoOBS");
/// Layout de 12 bytes: DWORD de estado (2 = ligado, 3 = desligado) + FILETIME.
const APPROVED_ENABLED: u32 = 2;
const APPROVED_DISABLED: u32 = 3;

/// Chave do registro aberta; fecha sozinha.
struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open(path: PCWSTR, access: windows::Win32::System::Registry::REG_SAM_FLAGS) -> Result<Key, WIN32_ERROR> {
    let mut k = HKEY::default();
    match unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path, None, access, &mut k) } {
        ERROR_SUCCESS => Ok(Key(k)),
        rc => Err(rc),
    }
}

/// O motivo de uma recusa do Windows, no idioma dele, com o código.
fn reason(rc: WIN32_ERROR) -> String {
    let msg = windows::core::Error::from_hresult(rc.to_hresult()).message();
    let msg = msg.trim().trim_end_matches('.');
    if msg.is_empty() {
        format!("{} {}", lang::tr("código"), rc.0)
    } else {
        format!("{msg} ({} {})", lang::tr("código"), rc.0)
    }
}

/// O comando da entrada do NoOBS no Run, se houver.
fn registered_command() -> Option<String> {
    let run = open(AUTORUN_KEY, KEY_QUERY_VALUE).ok()?;
    let mut size = 0u32;
    if unsafe { RegQueryValueExW(run.0, REG_VALUE, None, None, None, Some(&mut size)) } != ERROR_SUCCESS {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2).max(1)];
    let rc = unsafe { RegQueryValueExW(run.0, REG_VALUE, None, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
    if rc != ERROR_SUCCESS {
        return None;
    }
    let text = String::from_utf16_lossy(&buf);
    Some(text.trim_end_matches('\0').to_owned())
}

/// O exe de um comando do Run: o caminho entre aspas ou, sem elas, até o primeiro ` /`.
fn exe_of(cmd: &str) -> String {
    let cmd = cmd.trim();
    match cmd.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or("").to_owned(),
        None => cmd.split(" /").next().unwrap_or(cmd).trim().to_owned(),
    }
}

/// Não desligado pelo Gerenciador de Tarefas (sem a chave ou a entrada, vale ligado: o
/// Windows só cria quando o usuário desliga).
fn approved() -> bool {
    let Ok(approved) = open(APPROVED_KEY, KEY_QUERY_VALUE) else { return true };
    let mut data = [0u8; 12];
    let mut size = data.len() as u32;
    let rc = unsafe { RegQueryValueExW(approved.0, REG_VALUE, None, None, Some(data.as_mut_ptr()), Some(&mut size)) };
    if rc != ERROR_SUCCESS || size < 4 {
        return true;
    }
    // Qualquer coisa diferente de "ligado" (3, 0x83…) conta como desligado.
    u32::from_le_bytes([data[0], data[1], data[2], data[3]]) == APPROVED_ENABLED
}

/// Inicia de verdade no logon: a entrada está no Run, aponta para um exe que existe e não
/// foi desligada pelo Gerenciador de Tarefas.
pub fn is_autostart_enabled() -> bool {
    let Some(cmd) = registered_command() else { return false };
    let exe = exe_of(&cmd);
    !exe.is_empty() && std::path::Path::new(&exe).is_file() && approved()
}

/// Liga ou desliga. `Err`: o motivo, pronto para mostrar ao usuário (o que o Windows
/// recusou, ou o que ficou diferente do pedido depois de gravar).
pub fn set_autostart(enable: bool) -> Result<(), String> {
    // Teste: nunca na chave Run de verdade (abriria o exe de teste no login).
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("autostart:{enable}"));
        return Ok(());
    }
    #[allow(unreachable_code)]
    let result = write(enable);
    match &result {
        Ok(()) => log!("Autostart: {enable}"),
        Err(e) => log!("Autostart: {enable} falhou: {e}"),
    }
    result
}

fn write(enable: bool) -> Result<(), String> {
    let run = open(AUTORUN_KEY, KEY_SET_VALUE).map_err(|rc| lang::tr_with("O Windows não deixou abrir a lista de programas que iniciam com ele: {{reason}}.", &[("reason", &reason(rc))]))?;
    let exe = if enable {
        let exe = std::env::current_exe().map_err(|e| lang::tr_with("Não foi possível saber onde o NoOBS está instalado: {{reason}}.", &[("reason", &e.to_string())]))?;
        let exe = exe.to_string_lossy().into_owned();
        // Aspas no caminho: instalação com espaço.
        let value: Vec<u16> = format!("\"{exe}\" /autostart").encode_utf16().chain([0]).collect();
        let bytes = unsafe { std::slice::from_raw_parts(value.as_ptr() as *const u8, value.len() * 2) };
        let rc = unsafe { RegSetValueExW(run.0, REG_VALUE, None, REG_SZ, Some(bytes)) };
        if rc != ERROR_SUCCESS {
            return Err(lang::tr_with("O Windows recusou gravar o NoOBS na lista de programas que iniciam com ele: {{reason}}.", &[("reason", &reason(rc))]));
        }
        exe
    } else {
        let rc = unsafe { RegDeleteValueW(run.0, REG_VALUE) };
        if rc != ERROR_SUCCESS && rc != ERROR_FILE_NOT_FOUND {
            return Err(lang::tr_with("O Windows recusou tirar o NoOBS da lista de programas que iniciam com ele: {{reason}}.", &[("reason", &reason(rc))]));
        }
        String::new()
    };
    drop(run);
    // Usuário que desligou pelo Gerenciador de Tarefas e agora liga pelo NoOBS:
    // sem limpar a marca aqui, o Windows continuaria ignorando no logon. Sem a chave, nada
    // a limpar (vale ligado); a conferência abaixo pega o que não ficou.
    if let Ok(approved) = open(APPROVED_KEY, KEY_SET_VALUE | KEY_QUERY_VALUE) {
        let mut data = [0u8; 12];
        let status = if enable { APPROVED_ENABLED } else { APPROVED_DISABLED };
        data[..4].copy_from_slice(&status.to_le_bytes());
        let ft = unsafe { GetSystemTimeAsFileTime() };
        data[4..8].copy_from_slice(&ft.dwLowDateTime.to_le_bytes());
        data[8..].copy_from_slice(&ft.dwHighDateTime.to_le_bytes());
        unsafe {
            let _ = RegSetValueExW(approved.0, REG_VALUE, None, REG_BINARY, Some(&data));
        }
    }
    // A conferência: o que ficou no registro é o que foi pedido?
    if !enable {
        return match registered_command() {
            None => Ok(()),
            Some(_) => Err(lang::tr("O NoOBS continua na lista de programas que iniciam com o Windows: algum programa gravou a entrada de volta.")),
        };
    }
    let Some(cmd) = registered_command() else {
        return Err(lang::tr("A entrada foi gravada, mas sumiu do registro logo depois: algum programa (como o antivírus) a removeu ou bloqueou."));
    };
    if !exe_of(&cmd).eq_ignore_ascii_case(&exe) {
        return Err(lang::tr_with("A entrada no registro ficou apontando para outro programa: {{cmd}}.", &[("cmd", &cmd)]));
    }
    if !approved() {
        return Err(lang::tr("O Windows mantém o NoOBS desativado na inicialização. Ative-o em Gerenciador de Tarefas → Aplicativos de inicialização."));
    }
    Ok(())
}

/// No início do app: a entrada que o usuário ligou (no Run e não desligada) mas que aponta
/// para um exe que não existe mais (pasta antiga, instalação movida) passa a apontar para
/// este. O build de desenvolvimento não mexe: tomaria o lugar do instalado.
pub fn repair() {
    #[cfg(test)]
    {
        return;
    }
    #[allow(unreachable_code)]
    let Some(cmd) = registered_command() else {
        log!("Autostart: sem entrada no Run.");
        return;
    };
    let exe = exe_of(&cmd);
    // O estado no log: é o que se olha quando alguém diz que não iniciou com o Windows.
    log!("Autostart: Run = {cmd} (exe existe: {}, ativo no Gerenciador de Tarefas: {}).", std::path::Path::new(&exe).is_file(), approved());
    if (!exe.is_empty() && std::path::Path::new(&exe).is_file()) || !approved() || crate::version::is_dev_build() {
        return;
    }
    log!("Autostart: a entrada aponta para \"{exe}\", que nao existe mais; regravando com este exe.");
    let _ = set_autostart(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_do_comando_do_run() {
        assert_eq!(exe_of("\"C:\\Program Files\\NoOBS\\bin\\NoOBS.exe\" /autostart"), "C:\\Program Files\\NoOBS\\bin\\NoOBS.exe");
        assert_eq!(exe_of("C:\\NoOBS\\NoOBS.exe /autostart"), "C:\\NoOBS\\NoOBS.exe");
        assert_eq!(exe_of("  \"C:\\a b\\x.exe\"  "), "C:\\a b\\x.exe");
        assert_eq!(exe_of("\"\" /autostart"), "");
    }
}
