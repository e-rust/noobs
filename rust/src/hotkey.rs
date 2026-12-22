//! Parsing e formatação de combinações de tecla (as da aba Atalhos), e o texto delas
//! para o `GlobalHotkey` do Aylis ([`aylis_shortcut`]).
//!
//! Formato textual: tokens separados por `+`, sem diferenciar caixa.
//! Modificadores: `Ctrl`, `Shift`, `Alt`, `Win`. Tecla: `F1..F24`, `A..Z`,
//! `0..9`, `Space`, `Enter`, `Tab`, `Esc`, `Insert`, `Delete`, `Home`, `End`,
//! `PageUp`, `PageDown`, setas, `Numpad0..9`, `NumpadAdd`…, pontuação OEM e
//! as teclas de mídia. Exemplo: `Ctrl+Shift+F9`. Vazio = nenhum atalho.

// Os valores do `MOD_*` do Win32 (o formato guardado das combinações), em todas as
// plataformas.
pub const MOD_CTRL: u32 = 0x0002;
pub const MOD_SHIFT_: u32 = 0x0004;
pub const MOD_ALT_: u32 = 0x0001;
pub const MOD_WIN_: u32 = 0x0008;

// VK codes usados aqui (Win32). Declarados locais pra a tabela ficar legível.
const VK_BACK: u32 = 0x08;
const VK_TAB: u32 = 0x09;
const VK_RETURN: u32 = 0x0D;
pub const VK_PAUSE: u32 = 0x13;
/// Print Screen: os atalhos com ela vão com o `swallow` do `GlobalHotkey`, que a tira do
/// Windows (o recorte e a cópia da tela não acontecem).
pub const VK_SNAPSHOT: u32 = 0x2C;
const VK_ESCAPE: u32 = 0x1B;
const VK_SPACE: u32 = 0x20;
const VK_PRIOR: u32 = 0x21;
const VK_NEXT: u32 = 0x22;
const VK_END: u32 = 0x23;
const VK_HOME: u32 = 0x24;
const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;
const VK_INSERT: u32 = 0x2D;
const VK_DELETE: u32 = 0x2E;
const VK_NUMPAD0: u32 = 0x60;
const VK_MULTIPLY: u32 = 0x6A;
const VK_ADD: u32 = 0x6B;
const VK_SUBTRACT: u32 = 0x6D;
const VK_DECIMAL: u32 = 0x6E;
const VK_DIVIDE: u32 = 0x6F;
const VK_F1: u32 = 0x70;
const VK_F24: u32 = 0x87;
const VK_MEDIA_NEXT_TRACK: u32 = 0xB0;
const VK_MEDIA_PREV_TRACK: u32 = 0xB1;
const VK_MEDIA_STOP: u32 = 0xB2;
const VK_MEDIA_PLAY_PAUSE: u32 = 0xB3;
const VK_OEM_1: u32 = 0xBA;
const VK_OEM_PLUS: u32 = 0xBB;
const VK_OEM_COMMA: u32 = 0xBC;
const VK_OEM_MINUS: u32 = 0xBD;
const VK_OEM_PERIOD: u32 = 0xBE;
const VK_OEM_2: u32 = 0xBF;
const VK_OEM_3: u32 = 0xC0;
const VK_OEM_4: u32 = 0xDB;
const VK_OEM_5: u32 = 0xDC;
const VK_OEM_6: u32 = 0xDD;
const VK_OEM_7: u32 = 0xDE;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    /// Máscara `MOD_CONTROL | MOD_SHIFT | MOD_ALT | MOD_WIN`.
    pub modifiers: u32,
    pub vk: u32,
}

/// O atalho no formato do Aylis (o `shortcut` do `GlobalHotkey`). A pontuação vai pelo
/// caractere que a tecla dá no layout de agora: o Aylis volta dele para a mesma tecla (os
/// nomes daqui são os do teclado americano, e o `;` dele é o `ç` do ABNT2).
pub fn aylis_shortcut(hk: HotkeySpec) -> Option<String> {
    let key = match hk.vk {
        VK_PAUSE => "Pause".to_owned(),
        VK_OEM_1..=VK_OEM_3 | VK_OEM_4..=VK_OEM_7 => layout_char(hk.vk)?,
        vk => vk_to_name(vk)?,
    };
    let mut parts: Vec<&str> = Vec::new();
    if hk.modifiers & MOD_CTRL != 0 {
        parts.push("Ctrl");
    }
    if hk.modifiers & MOD_SHIFT_ != 0 {
        parts.push("Shift");
    }
    if hk.modifiers & MOD_ALT_ != 0 {
        parts.push("Alt");
    }
    if hk.modifiers & MOD_WIN_ != 0 {
        parts.push("Win");
    }
    parts.push(&key);
    Some(parts.join("+"))
}

/// O caractere que a tecla `vk` dá no layout de agora, sem Shift (`None`: nenhum).
/// Fora do Windows não há como perguntar o layout sem a tela: o do teclado americano, o
/// mesmo que o código da tecla quer dizer.
#[cfg(not(windows))]
fn layout_char(vk: u32) -> Option<String> {
    let c = match vk {
        0xBA => ';',
        0xBB => '=',
        0xBC => ',',
        0xBD => '-',
        0xBE => '.',
        0xBF => '/',
        0xC0 => '`',
        0xDB => '[',
        0xDC => '\\',
        0xDD => ']',
        0xDE => '\'',
        _ => return None,
    };
    Some(c.to_string())
}

#[cfg(windows)]
fn layout_char(vk: u32) -> Option<String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{MapVirtualKeyW, MAPVK_VK_TO_CHAR};
    // SAFETY: só consulta o layout do teclado. O bit alto marca a tecla morta (o acento).
    let code = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_CHAR) } & 0x7FFF;
    char::from_u32(code).filter(|c| *c != '\0' && !c.is_control()).map(|c| c.to_string())
}

fn vk_to_name(vk: u32) -> Option<String> {
    let s = match vk {
        VK_F1..=VK_F24 => return Some(format!("F{}", vk - VK_F1 + 1)),
        0x30..=0x39 | 0x41..=0x5A => return Some(char::from_u32(vk)?.to_string()),
        VK_NUMPAD0..=0x69 => return Some(format!("Numpad{}", vk - VK_NUMPAD0)),
        VK_SPACE => "Space",
        VK_RETURN => "Enter",
        VK_TAB => "Tab",
        VK_ESCAPE => "Esc",
        VK_INSERT => "Insert",
        VK_DELETE => "Delete",
        VK_HOME => "Home",
        VK_END => "End",
        VK_PRIOR => "PageUp",
        VK_NEXT => "PageDown",
        VK_LEFT => "Left",
        VK_RIGHT => "Right",
        VK_UP => "Up",
        VK_DOWN => "Down",
        VK_BACK => "Backspace",
        // O rótulo reflete o que está impresso no teclado; o parse aceita
        // "Pause" e "Pause/Break" (config antigo).
        VK_PAUSE => "Pause/Break",
        VK_SNAPSHOT => "PrintScreen",
        VK_ADD => "NumpadAdd",
        VK_SUBTRACT => "NumpadSubtract",
        VK_MULTIPLY => "NumpadMultiply",
        VK_DIVIDE => "NumpadDivide",
        VK_DECIMAL => "NumpadDecimal",
        VK_OEM_MINUS => "-",
        VK_OEM_PLUS => "=",
        VK_OEM_COMMA => ",",
        VK_OEM_PERIOD => ".",
        VK_OEM_1 => ";",
        VK_OEM_2 => "/",
        VK_OEM_3 => "`",
        VK_OEM_4 => "[",
        VK_OEM_5 => "\\",
        VK_OEM_6 => "]",
        VK_OEM_7 => "'",
        VK_MEDIA_PLAY_PAUSE => "MediaPlayPause",
        VK_MEDIA_STOP => "MediaStop",
        VK_MEDIA_PREV_TRACK => "MediaPrev",
        VK_MEDIA_NEXT_TRACK => "MediaNext",
        _ => return None,
    };
    Some(s.to_owned())
}

fn name_to_vk(name: &str) -> u32 {
    let s = name.trim();
    let mut chars = s.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        // Para letra/dígito o código do caractere É o VK, mas
        // para pontuação NÃO (`'-'` = 45 = VK_INSERT). Espelho do vk_to_name.
        return match c {
            'A'..='Z' | '0'..='9' => c as u32,
            'a'..='z' => c.to_ascii_uppercase() as u32,
            '-' => VK_OEM_MINUS,
            '=' => VK_OEM_PLUS,
            ',' => VK_OEM_COMMA,
            '.' => VK_OEM_PERIOD,
            ';' => VK_OEM_1,
            '/' => VK_OEM_2,
            '`' => VK_OEM_3,
            '[' => VK_OEM_4,
            '\\' => VK_OEM_5,
            ']' => VK_OEM_6,
            '\'' => VK_OEM_7,
            _ => 0,
        };
    }
    let up = s.to_ascii_uppercase();
    if let Some(n) = up.strip_prefix('F').and_then(|r| r.parse::<u32>().ok()) {
        if (1..=24).contains(&n) {
            return VK_F1 + n - 1;
        }
    }
    if let Some(n) = up.strip_prefix("NUMPAD").filter(|r| r.len() == 1).and_then(|r| r.parse::<u32>().ok()) {
        return VK_NUMPAD0 + n;
    }
    match up.as_str() {
        "SPACE" => VK_SPACE,
        "ENTER" => VK_RETURN,
        "TAB" => VK_TAB,
        "ESC" | "ESCAPE" => VK_ESCAPE,
        "INSERT" => VK_INSERT,
        "DELETE" => VK_DELETE,
        "HOME" => VK_HOME,
        "END" => VK_END,
        "PAGEUP" => VK_PRIOR,
        "PAGEDOWN" => VK_NEXT,
        "LEFT" => VK_LEFT,
        "RIGHT" => VK_RIGHT,
        "UP" => VK_UP,
        "DOWN" => VK_DOWN,
        "BACKSPACE" => VK_BACK,
        "PAUSE" | "BREAK" | "PAUSE/BREAK" => VK_PAUSE,
        "PRINTSCREEN" | "PRINT" | "PRTSC" | "PRTSCN" | "PRTSCR" => VK_SNAPSHOT,
        "NUMPADADD" => VK_ADD,
        "NUMPADSUBTRACT" => VK_SUBTRACT,
        "NUMPADMULTIPLY" => VK_MULTIPLY,
        "NUMPADDIVIDE" => VK_DIVIDE,
        "NUMPADDECIMAL" => VK_DECIMAL,
        "MEDIAPLAYPAUSE" => VK_MEDIA_PLAY_PAUSE,
        "MEDIASTOP" => VK_MEDIA_STOP,
        "MEDIAPREV" => VK_MEDIA_PREV_TRACK,
        "MEDIANEXT" => VK_MEDIA_NEXT_TRACK,
        _ => 0,
    }
}

/// `"Ctrl+Shift+F9"` → spec. `None` se vazio, sem tecla ou tecla desconhecida.
pub fn parse_hotkey(spec: &str) -> Option<HotkeySpec> {
    let mut modifiers = 0;
    let mut key = "";
    for tok in spec.split('+') {
        let t = tok.trim();
        match t.to_ascii_uppercase().as_str() {
            "" => {}
            "CTRL" | "CONTROL" => modifiers |= MOD_CTRL,
            "SHIFT" => modifiers |= MOD_SHIFT_,
            "ALT" => modifiers |= MOD_ALT_,
            "WIN" => modifiers |= MOD_WIN_,
            _ => key = t,
        }
    }
    // `Ctrl++`: o split dá dois tokens vazios no fim e a tecla seria `+`, que
    // não é aceita (não há VK pra ela no mapa).
    if key.is_empty() {
        return None;
    }
    let vk = name_to_vk(key);
    (vk != 0).then_some(HotkeySpec { modifiers, vk })
}

/// Inverso do [`parse_hotkey`], na ordem canônica Ctrl, Shift, Alt, Win.
pub fn format_hotkey(modifiers: u32, vk: u32) -> String {
    let Some(key) = vk_to_name(vk) else { return String::new() };
    let mut parts: Vec<String> = Vec::new();
    for (bit, name) in [(MOD_CTRL, "Ctrl"), (MOD_SHIFT_, "Shift"), (MOD_ALT_, "Alt"), (MOD_WIN_, "Win")] {
        if modifiers & bit != 0 {
            parts.push(name.to_owned());
        }
    }
    parts.push(key);
    parts.join("+")
}

/// Combinação reservada pelo Windows (o `RegisterHotKey` nunca dispararia)?
/// Devolve a CHAVE i18n do motivo. Match exato de modificadores. Espelho do
/// `RESERVED_HOTKEYS` da UI, que bloqueia antes; isto pega config editado a mão.
pub fn reserved_reason(modifiers: u32, vk: u32) -> Option<&'static str> {
    let (c, s, a, w) = (MOD_CTRL, MOD_SHIFT_, MOD_ALT_, MOD_WIN_);
    let key = match (modifiers, vk) {
        (m, VK_DELETE) if m == c | a => "ctrlAltDel",
        (m, VK_TAB) if m == a => "altTab",
        (m, 0x73) if m == a => "altF4",
        (m, VK_ESCAPE) if m == a => "altEsc",
        (m, VK_SPACE) if m == a => "altSpace",
        (m, VK_ESCAPE) if m == c => "ctrlEsc",
        (m, VK_TAB) if m == w => "winTab",
        (m, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT) if m == w => "winArrows",
        (m, VK_OEM_PERIOD) if m == w => "winPeriod",
        (m, VK_OEM_1) if m == w => "winSemicolon",
        (m, 0x53) if m == w | s => "winShiftS",
        (m, k) if m == w => match char::from_u32(k).unwrap_or('\0') {
            'L' => "winL",
            'D' => "winD",
            'E' => "winE",
            'R' => "winR",
            'I' => "winI",
            'X' => "winX",
            'A' => "winA",
            'S' => "winS",
            'Q' => "winQ",
            'M' => "winM",
            'P' => "winP",
            'V' => "winV",
            'G' => "winG",
            'K' => "winK",
            'H' => "winH",
            'U' => "winU",
            'B' => "winB",
            'T' => "winT",
            'W' => "winW",
            _ => return None,
        },
        _ => return None,
    };
    Some(match key {
        "ctrlAltDel" => "Ctrl+Alt+Del é a chamada de atenção segura do Windows.",
        "altTab" => "Alt+Tab é o alternador de tarefas do Windows.",
        "altF4" => "Alt+F4 fecha a janela atual no Windows.",
        "altEsc" => "Alt+Esc alterna entre janelas no Windows.",
        "altSpace" => "Alt+Space abre o menu de sistema da janela.",
        "ctrlEsc" => "Ctrl+Esc abre o menu Iniciar do Windows.",
        "winTab" => "Win+Tab abre a Visão de Tarefas do Windows.",
        "winArrows" => "Win+Setas controla o snap de janelas no Windows.",
        "winPeriod" => "Win+. abre o seletor de emojis do Windows.",
        "winSemicolon" => "Win+; abre o seletor de emojis do Windows.",
        "winShiftS" => "Win+Shift+S abre a Captura de Tela do Windows.",
        "winL" => "Win+L bloqueia a estação de trabalho no Windows.",
        "winD" => "Win+D mostra a área de trabalho no Windows.",
        "winE" => "Win+E abre o Explorador de Arquivos no Windows.",
        "winR" => "Win+R abre a caixa Executar do Windows.",
        "winI" => "Win+I abre as Configurações do Windows.",
        "winX" => "Win+X abre o menu de power user do Windows.",
        "winA" => "Win+A abre a Central de Ações do Windows.",
        "winS" => "Win+S abre a Pesquisa do Windows.",
        "winQ" => "Win+Q abre a Pesquisa do Windows.",
        "winM" => "Win+M minimiza todas as janelas no Windows.",
        "winP" => "Win+P abre o seletor de projeção do Windows.",
        "winV" => "Win+V abre o histórico da área de transferência do Windows.",
        "winG" => "Win+G abre a Game Bar do Windows.",
        "winK" => "Win+K abre o Conectar do Windows.",
        "winH" => "Win+H abre o ditado por voz do Windows.",
        "winU" => "Win+U abre a Central de Facilidade de Acesso do Windows.",
        "winB" => "Win+B foca na bandeja do sistema do Windows.",
        "winT" => "Win+T foca na barra de tarefas do Windows.",
        _ => "Win+W abre os Widgets do Windows.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta_canonica() {
        let hk = parse_hotkey("shift+ctrl+f9").unwrap();
        assert_eq!(hk, HotkeySpec { modifiers: MOD_CTRL | MOD_SHIFT_, vk: VK_F1 + 8 });
        assert_eq!(format_hotkey(hk.modifiers, hk.vk), "Ctrl+Shift+F9");
    }

    #[test]
    fn pontuacao_oem_nao_vira_outra_tecla() {
        // '-' não pode virar Insert, ';' não pode sumir.
        for s in ["Ctrl+-", "Ctrl+.", "Ctrl+;", "Ctrl+/", "Ctrl+[", "Ctrl+\\", "Ctrl+'", "Ctrl+`", "Ctrl+=", "Ctrl+,", "Ctrl+]"] {
            let hk = parse_hotkey(s).unwrap();
            assert_eq!(format_hotkey(hk.modifiers, hk.vk), s, "{s}");
        }
    }

    /// O texto que vai para o `GlobalHotkey` do Aylis: ele lê cada tecla da lista.
    #[test]
    fn o_aylis_le_o_atalho() {
        for s in ["Pause/Break", "Ctrl+Shift+Pause/Break", "PrintScreen", "Alt+PrintScreen", "Ctrl+Alt+F9", "Win+Numpad5", "NumpadAdd", "MediaPlayPause", "MediaPrev", "Ctrl+Space", "Shift+Delete", "Ctrl+-", "Ctrl+="] {
            let hk = parse_hotkey(s).unwrap();
            let a = aylis_shortcut(hk).unwrap_or_else(|| panic!("{s}: sem texto do Aylis"));
            assert!(aylis::core::keys::parse_shortcut(&a).is_some(), "{s} -> {a}");
        }
        assert_eq!(aylis_shortcut(parse_hotkey("Ctrl+Shift+Pause/Break").unwrap()).as_deref(), Some("Ctrl+Shift+Pause"));
        assert_eq!(aylis_shortcut(parse_hotkey("PrintScreen").unwrap()).as_deref(), Some("PrintScreen"));
    }

    #[test]
    fn pause_aceita_os_dois_nomes() {
        assert_eq!(parse_hotkey("Pause").unwrap().vk, VK_PAUSE);
        assert_eq!(format_hotkey(0, parse_hotkey("pause/break").unwrap().vk), "Pause/Break");
    }

    #[test]
    fn print_screen_aceita_os_nomes_do_teclado() {
        for s in ["PrintScreen", "prtsc", "PrtScn", "Print"] {
            assert_eq!(parse_hotkey(s).unwrap().vk, VK_SNAPSHOT, "{s}");
        }
        assert_eq!(format_hotkey(MOD_CTRL, VK_SNAPSHOT), "Ctrl+PrintScreen");
    }

    #[test]
    fn invalidos() {
        assert!(parse_hotkey("").is_none());
        assert!(parse_hotkey("Ctrl+Shift").is_none());
        assert!(parse_hotkey("Ctrl+Banana").is_none());
        assert!(parse_hotkey("F25").is_none());
    }

    #[test]
    fn reservados_so_com_os_modificadores_exatos() {
        let wl = parse_hotkey("Win+L").unwrap();
        assert_eq!(reserved_reason(wl.modifiers, wl.vk), Some("Win+L bloqueia a estação de trabalho no Windows."));
        let cwl = parse_hotkey("Ctrl+Win+L").unwrap();
        assert_eq!(reserved_reason(cwl.modifiers, cwl.vk), None);
        let a4 = parse_hotkey("Alt+F4").unwrap();
        assert_eq!(reserved_reason(a4.modifiers, a4.vk), Some("Alt+F4 fecha a janela atual no Windows."));
        let wss = parse_hotkey("Win+Shift+S").unwrap();
        assert_eq!(reserved_reason(wss.modifiers, wss.vk), Some("Win+Shift+S abre a Captura de Tela do Windows."));
    }
}
