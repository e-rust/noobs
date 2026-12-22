//! Editar um print já salvo (o Editar do visualizador e do menu da galeria): abre o mesmo
//! editor do print ([`crate::print_editor`]), dentro da janela do NoOBS, com a imagem dele e
//! grava o resultado.
//!
//! * Salvar troca o print: o nome e a data ficam, e o de antes vai para a Lixeira;
//! * Salvar como cópia grava outro arquivo ao lado;
//! * Copiar só põe na área de transferência;
//! * Fixar mostra o resultado por cima das outras janelas ([`crate::print_pin`]), sem gravar.
//!
//! Como no print da tela, salvar também copia.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use crate::engine::AreaRect;
use crate::print_editor::{self, ShotAction, ShotDone};
use crate::screenshot::{self, Shot};
use crate::{bridge, lang, log, mainthread, player};

thread_local! {
    /// O print sendo editado.
    static PATH: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Abre o print `path` no editor (a leitura do PNG fica numa thread).
pub fn open(path: &str) {
    if path.is_empty() || !screenshot::is_print_file(path) || print_editor::is_editing() {
        return;
    }
    let path = path.to_owned();
    let spawned = std::thread::Builder::new().name("noobs-print-edit".into()).spawn(move || {
        let image = image::open(&path).map(|i| i.to_rgba8());
        mainthread::queue(move || match image {
            Ok(img) => {
                let (w, h) = (img.width() as i32, img.height() as i32);
                if print_editor::start_edit(on_done, img.into_raw(), w, h) {
                    log!("Print: editando {path}.");
                    PATH.with(|p| *p.borrow_mut() = path);
                }
            }
            Err(e) => {
                log!("Print: nao abriu {path} para editar ({e}).");
                crate::app_view::show_toast(&lang::tr("Erro"), &lang::tr("Não foi possível abrir o print."), true, 0);
            }
        });
    });
    if let Err(e) = spawned {
        log!("Print: thread nao subiu ({e}).");
    }
}

/// O editor terminou (`None`: cancelado, o print fica como estava).
fn on_done(done: Option<ShotDone>) {
    let path = PATH.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let Some(done) = done else { return };
    let shot = Shot { area: AreaRect { x: 0, y: 0, ..done.area }, rgba: done.rgba };
    let copy = match done.action {
        ShotAction::Copy => return screenshot::deliver_copy(shot),
        ShotAction::Pin => return crate::print_pin::open(shot, false),
        ShotAction::SaveOpen => true,
        ShotAction::Save => false,
    };
    let spawned = std::thread::Builder::new().name("noobs-print-edit".into()).spawn(move || {
        let copied = screenshot::copy_to_clipboard(&shot);
        let saved = if copy { save_copy(Path::new(&path), &shot) } else { replace(Path::new(&path), &shot) };
        // A miniatura do cache é a da imagem de antes.
        let thumb = saved.as_ref().ok().and_then(|p| {
            let p = p.to_string_lossy();
            player::forget_thumb(&p);
            player::ensure_recording_meta(&p).map(|(_, thumb)| thumb)
        });
        mainthread::queue(move || match saved {
            Ok(new) => {
                log!("Print: edicao salva em {} (area de transferencia: {copied}).", new.display());
                let name = new.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let msg = if copied { lang::tr_with("{{file}} — também copiado para a área de transferência.", &[("file", &name)]) } else { name };
                crate::view::call(move |v| v.toast(&lang::tr("Print salvo"), &msg, false, 0));
                let new = new.to_string_lossy().into_owned();
                if copy {
                    bridge::push_print_added(&new);
                } else {
                    bridge::push_recordings();
                    bridge::push_recording_meta(&new, 0, &thumb.unwrap_or_default());
                }
                crate::app_view::with_ui(move |ui| crate::app_viewer::edited(ui, &path, &new));
            }
            Err(e) => {
                log!("Print: falhou ao salvar a edicao ({e}).");
                bridge::post_error(lang::tr_with("Não foi possível salvar o print: {{error}}", &[("error", &e)]));
            }
        });
    });
    if let Err(e) = spawned {
        log!("Print: thread nao subiu ({e}).");
    }
}

fn write(shot: &Shot, path: &Path) -> Result<(), String> {
    image::save_buffer_with_format(path, &shot.rgba, shot.area.w as u32, shot.area.h as u32, image::ColorType::Rgba8, image::ImageFormat::Png)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Um nome livre na pasta de `path`, a partir do dele com `suffix`.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    screenshot::file_path_at(path.parent().unwrap_or(Path::new("")), &format!("{stem}{suffix}"))
}

fn save_copy(path: &Path, shot: &Shot) -> Result<PathBuf, String> {
    let new = beside(path, "");
    write(shot, &new)?;
    Ok(new)
}

/// Troca o print `path` por `shot`. A imagem nova é gravada inteira antes de tocar na de
/// antes, que vai para a Lixeira (se não for, fica ao lado, com "(original)" no nome).
fn replace(path: &Path, shot: &Shot) -> Result<PathBuf, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    let temp = path.with_extension("png.tmp");
    if let Err(e) = write(shot, &temp) {
        let _ = std::fs::remove_file(&temp);
        return Err(e);
    }
    // A data fica: o print não muda de lugar na galeria.
    if let Ok(date) = std::fs::metadata(path).and_then(|m| m.modified()) {
        let _ = std::fs::File::options().write(true).open(&temp).and_then(|f| f.set_modified(date));
    }
    // O print pode ter sumido (apagado com o editor aberto): aí só entra o novo.
    let old = path.exists().then(|| beside(path, " (original)"));
    if let Some(old) = &old {
        if let Err(e) = std::fs::rename(path, old) {
            let _ = std::fs::remove_file(&temp);
            return Err(err(e));
        }
    }
    if let Err(e) = std::fs::rename(&temp, path) {
        if let Some(old) = &old {
            let _ = std::fs::rename(old, path);
        }
        let _ = std::fs::remove_file(&temp);
        return Err(err(e));
    }
    if let Some(old) = old {
        if !bridge::delete_to_recycle_bin(&old.to_string_lossy()) {
            log!("Print: o original ficou em {}.", old.display());
        }
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(w: i32, h: i32) -> Shot {
        Shot { area: AreaRect { x: 0, y: 0, w, h }, rgba: [200, 10, 10, 255].repeat((w * h) as usize) }
    }

    fn size(path: &Path) -> (u32, u32) {
        image::image_dimensions(path).unwrap()
    }

    /// Salvar troca a imagem, com o mesmo nome e a mesma data; a de antes vai para a Lixeira.
    #[test]
    fn salvar_troca_o_print() {
        let t = crate::testkit::begin();
        let path = PathBuf::from(t.path("2026-12-04 10-00-00.png"));
        write(&shot(20, 10), &path).unwrap();
        let date = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        std::fs::File::options().write(true).open(&path).unwrap().set_modified(date).unwrap();

        assert_eq!(replace(&path, &shot(8, 6)).unwrap(), path);
        assert_eq!(size(&path), (8, 6));
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), date);
        let recycled: Vec<String> = crate::testkit::effects().into_iter().filter(|e| e.starts_with("recycle:")).collect();
        assert_eq!(recycled, vec![format!("recycle:{}", t.path("2026-12-04 10-00-00 (original).png"))]);
        assert_eq!(std::fs::read_dir(&t.rec).unwrap().count(), 1, "sem sobras na pasta");
    }

    /// A cópia fica ao lado e o print de antes não muda.
    #[test]
    fn salvar_como_copia() {
        let t = crate::testkit::begin();
        let path = PathBuf::from(t.path("a.png"));
        write(&shot(20, 10), &path).unwrap();
        let new = save_copy(&path, &shot(8, 6)).unwrap();
        assert_eq!(new, PathBuf::from(t.path("a (2).png")));
        assert_eq!((size(&path), size(&new)), ((20, 10), (8, 6)));
    }
}
