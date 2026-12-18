//! NoOBS — gravador de tela com motor de captura próprio (D3D11 + WGC +
//! WASAPI + libavcodec) e UI nativa no Aylis. Sem libobs: o runtime é o exe e
//! as DLLs do FFmpeg.
//!
//! Camadas:
//! 1. bindings raw — [`ffi::ffmpeg`]
//! 2. captura e mídia — [`capture`], `ffmpeg_ops`, `ffmpeg_export`
//! 3. domínio — `native_engine`, `encoder`, `probe`, `config`, `lang`, `types`
//! 4. orquestração — `bridge` (handlers), `view` (core → interface),
//!    `app_view` (a janela do aylis), `forms` (os eventos dos forms), `ui`
//!    (host: janela oculta, bandeja, laço)
//!
//! Biblioteca + binário: o `main.rs` só chama [`run_app`]. Os testes rodam
//! sempre FORA do app: `#[cfg(test)]` (só no `cargo test`) e os executáveis
//! de `tests/` (feature `app-tests`, ver `modulos!`).

/// O projeto Aylis embutido (forms, temas, assets, traduções): a janela e o idioma saem dele.
pub static PROJECT: aylis::EmbeddedProject = aylis::include_project!();


/// Os módulos são PRIVADOS no build normal: o exe não expõe nada. Só com a
/// feature `app-tests` eles viram públicos, pros executáveis de teste de
/// `tests/` — que rodam FORA do app — chamarem o motor e o dispatch direto.
/// Nenhum código de teste entra no exe por aqui: a feature só muda a
/// visibilidade.
macro_rules! modulos {
    ($($m:ident),* $(,)?) => {
        $(
            #[cfg(not(feature = "app-tests"))]
            mod $m;
            #[cfg(feature = "app-tests")]
            #[doc(hidden)]
            pub mod $m;
        )*
    };
}

// `log` e `ffi` fora da macro: eles definem macros `#[macro_export]` (`log!`,
// `dll_api!`), que não podem nascer de um módulo declarado por macro — o
// `use crate::log` / `use crate::dll_api` dos outros módulos quebraria.
#[cfg(not(feature = "app-tests"))]
mod log;
#[cfg(feature = "app-tests")]
#[doc(hidden)]
pub mod log;
#[cfg(not(feature = "app-tests"))]
mod ffi;
#[cfg(feature = "app-tests")]
#[doc(hidden)]
pub mod ffi;

/// Motor de captura. Público: o executável de teste
/// `tests/captura.rs` o usa direto.
pub mod capture;

/// O que a IDE do aylis gera (não edite): as structs dos forms, o acesso tipado e o
/// registro; os arquivos dos forms ficam em `src/forms/`.
#[path = "../generated/mod.rs"]
pub mod generated;

modulos! {
    crash,
    app_export,
    app_library,
    app_main,
    app_player,
    app_viewer,
    app_settings,
    app_picker,
    app_view,
    sounds,
    view,
    assets,
    native_engine,
    audio_tracks,
    audio_watch,
    autostart,
    bridge,
    config,
    elevate,
    encoder,
    engine,
    export_captions,
    file_meta,
    ffmpeg_export,
    ffmpeg_ops,
    gpu_usage,
    hotkey,
    hotkeys,
    lang,
    numbers_pt,
    local_asr,
    ocr,
    lock_detector,
    mainthread,
    mic_watch,
    playback,
    player,
    probe,
    proc_watch,
    rec_indicator,
    record_icon,
    record_watch,
    scene,
    single_instance,
    startup_check,
    text_file,
    time_stretch,
    transcribe,
    tray,
    types,
    update,
    ui,
    version,
    win,
    win_audio_meter,
    win_http,
    win_proc,
    win_preview,
    win_webcam,
    win_windows,
    area_select,
    area_frame,
    screenshot,
    print_key,
    annotate,
    pointer,
    system_cursor,
    snap_windows,
    print_edit,
    print_editor,
    window_watch,
}

// O passeio pelas telas (NOOBS_TOUR), para comparar com a versão anterior.
#[cfg(feature = "dev")]
mod tour;

// Os testes de unidade ficam em `src/tests/` (o kit, os de mídia e, pelo
// `bridge`, os das mensagens); os que gravam a tela de verdade, em `tests/`.
#[cfg(test)]
#[path = "tests/testkit.rs"]
mod testkit;
#[cfg(test)]
#[path = "tests/media/mod.rs"]
mod media_tests;

/// Ponto de entrada do exe (o `main.rs` só chama isto): o crate é lib + bin
/// pra que os testes em `tests/` enxerguem os módulos.
pub fn run_app() {
    let cmd = win::cmdline_lower();
    log::init_log();
    log!("===== NoOBS startup ({}) =====", version::APP_VERSION);
    log!("Dispatcher: cmdline=\"{cmd}\"");

    // "Abrir como administrador": reabre elevado ANTES do mutex de instância
    // única e de qualquer janela (pela tarefa, sem o UAC; sem ela, pelo UAC).
    // Recusado no UAC, segue normal. O lançador sai sem marcar nada no log de quedas:
    // quem confere a execução anterior é a cópia que fica.
    elevate::sync_installer_choice();
    if elevate::relaunch_elevated_if_wanted() {
        return;
    }
    // Toda queda vai pro log: o panic com a pilha, o crash nativo com a pilha e um
    // minidump, e a execução anterior que não fechou (ver `crash.rs`).
    crash::install();
    elevate::remove_old_task();
    elevate::let_user_terminate();

    lang::init_language();

    bridge::install_hooks();
    ui::run();
    log::log("Dispatcher: ui::run retornou — processo encerrando.");
    crash::mark_clean_exit();
}
