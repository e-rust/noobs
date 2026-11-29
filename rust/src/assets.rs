//! Restos de versões anteriores no perfil do usuário. As traduções são as do Aylis
//! (`locales/`, embutidas com o projeto) e a interface vai no exe pelo `build.rs`.

use std::path::Path;

use crate::log;

/// Restos de versões anteriores no perfil, apagados no arranque: a interface extraída em
/// `%LOCALAPPDATA%\NoOBS\ui\` e a versão Delphi em `%LOCALAPPDATA%\NoOBS\bin\64bit\`.
///
/// Os dados do WebView2 (`%LOCALAPPDATA%\TNoOBS\`) NÃO saem daqui: enquanto a
/// versão web estiver instalada na mesma máquina ela depende deles, e apagar
/// a pasta deixou o WebView2 dela sem subir. Quem remove é
/// o instalador.
pub fn remove_old_ui_folders() {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_default();
    if base.is_empty() {
        return;
    }
    let root = Path::new(&base).join("NoOBS");
    remove_dir(&root.join("ui"));
    // A versão Delphi instalada em `%LOCALAPPDATA%\NoOBS\bin\64bit\`: o instalador desta
    // instala por cima, em `bin\`, e troca a desinstalação e o iniciar com o Windows; a pasta
    // dela fica sem uso. Aberta, ela não chega aqui: a trava de instância única é a mesma, e
    // esta sai antes. São centenas de arquivos: numa thread, para não atrasar a abertura.
    let delphi = root.join("bin").join("64bit");
    if delphi.is_dir() && !runs_from(&delphi) {
        std::thread::spawn(move || remove_dir(&delphi));
    }
}

/// O exe que está rodando fica dentro de `dir`.
fn runs_from(dir: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    match (std::env::current_exe().ok().and_then(|e| canon(&e)), canon(dir)) {
        (Some(exe), Some(dir)) => exe.starts_with(dir),
        // Na dúvida, não apaga.
        _ => true,
    }
}

fn remove_dir(dir: &Path) {
    if !dir.is_dir() {
        return;
    }
    match std::fs::remove_dir_all(dir) {
        Ok(()) => log!("Limpeza: pasta antiga apagada ({}).", dir.display()),
        Err(e) => log!("Limpeza: nao consegui apagar a pasta antiga \"{}\": {e}", dir.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O exe dentro da pasta não a apaga; fora dela, apaga.
    #[test]
    fn nao_apaga_a_pasta_do_proprio_exe() {
        let exe_dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        assert!(runs_from(&exe_dir));
        assert!(runs_from(Path::new("Z:\\nao\\existe")), "sem a pasta, na dúvida, não apaga");
        let other = std::env::temp_dir().join(format!("noobs-limpeza-{}", std::process::id()));
        std::fs::create_dir_all(other.join("sub")).unwrap();
        std::fs::write(other.join("sub").join("a.dll"), b"x").unwrap();
        assert!(!runs_from(&other));
        remove_dir(&other);
        assert!(!other.exists());
    }
}
