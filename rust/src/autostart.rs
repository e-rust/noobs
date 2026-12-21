//! Entrada do NoOBS no início com o Windows, pelo Aylis (`start_with_login`).
//!
//! Comando registrado em `HKCU\...\Run` (o valor `noobs`, o id do projeto, o mesmo do
//! instalador): `"<exe>" /autostart`. O flag é só um MARCADOR de origem ("fui lançado pelo
//! logon"): bandeja ou janela visível é decidido em runtime pelo `closeToTray`.
//!
//! Quem decide se a entrada existe é o INSTALADOR. O app só lê (toggle da UI e menu da
//! bandeja) e escreve quando o USUÁRIO troca. Ligado quer dizer: a entrada aponta para ESTE
//! exe e não foi desligada no Gerenciador de Tarefas (o Aylis lê o `StartupApproved` e religa
//! ali ao ligar).
//!
//! Gravar confere o resultado: o que o Windows recusou, ou o que ficou diferente do pedido
//! (um antivírus que apaga a entrada), volta como erro com o motivo, para a interface mostrar.

use crate::{lang, log};

/// Inicia de verdade no logon: a entrada está no Run, aponta para este exe e não foi
/// desligada pelo Gerenciador de Tarefas.
pub fn is_autostart_enabled() -> bool {
    aylis::platform::start_with_login()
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
    aylis::platform::set_start_with_login_args(enable, &["/autostart".to_owned()])?;
    // A conferência: o que ficou no registro é o que foi pedido?
    match (enable, aylis::platform::start_with_login()) {
        (false, true) => Err(lang::tr("O NoOBS continua na lista de programas que iniciam com o Windows: algum programa gravou a entrada de volta.")),
        (true, false) => Err(lang::tr("A entrada foi gravada, mas sumiu do registro logo depois: algum programa (como o antivírus) a removeu ou bloqueou.")),
        _ => Ok(()),
    }
}

/// No início do app: o estado no log, que é o que se olha quando alguém diz que não iniciou
/// com o Windows. A entrada é do instalador (ele a regrava a cada instalação).
pub fn repair() {
    log!("Autostart: {}.", if is_autostart_enabled() { "ligado (aponta para este exe)" } else { "desligado para este exe" });
}


