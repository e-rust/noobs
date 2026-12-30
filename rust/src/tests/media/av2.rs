//! AV2 (experimental): exportar e abrir de volta pelas `noobs-av2-*.dll`. Sem elas em
//! `runtime\` cada teste avisa e sai.

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::amostras::path;
use super::export::base;
use super::need_dlls;
use super::util::{near, of_kind, packets, png_size, probe};
use crate::ffi::av2::{self, AV2_ENCODER};
use crate::ffi::av2_worker::{self, tests as worker};
use crate::ffi::ffmpeg::{AVMEDIA_TYPE_AUDIO, AVMEDIA_TYPE_VIDEO};
use crate::ffmpeg_export::*;
use crate::ffmpeg_ops::{extract_frame_jpeg, extract_frame_png};
use crate::playback::{Out, Playback, ViewSpec};

macro_rules! need_av2 {
    () => {
        need_dlls!();
        if !av2::available() {
            eprintln!(r"noobs-av2-*.dll ausentes (runtime\) — teste pulado.");
            return;
        }
    };
}

/// Os primeiros `sec` segundos da gravação comum (320×180, 30 fps, 2 faixas) em AV2.
fn opts(dst: &str, sec: f64) -> ExportOptions {
    let mut o = base(&path("h264_2faixas.mkv"), dst);
    o.segments = vec![ExportSegment { start_sec: 0.0, end_sec: sec }];
    o.container = "matroska".into();
    o.encoder_name = AV2_ENCODER.into();
    o
}

/// PSNR entre dois PNGs do mesmo tamanho (RGB).
fn psnr(a: &str, b: &str) -> f64 {
    let rgb = |p: &str| image::open(p).unwrap().to_rgb8().into_raw();
    let (a, b) = (rgb(a), rgb(b));
    assert_eq!(a.len(), b.len());
    let e: f64 = a.iter().zip(&b).map(|(x, y)| (*x as f64 - *y as f64).powi(2)).sum::<f64>() / a.len() as f64;
    10.0 * (255.0 * 255.0 / e.max(1e-9)).log10()
}

/// Um pacote por quadro, no tempo certo, com o som copiado; e a imagem é a da origem.
#[test]
fn exporta_e_abre_de_volta() {
    need_av2!();
    let o = opts("av2.mkv", 3.0);
    let vistos = Mutex::new(Vec::new());
    let cb = |p: f64| vistos.lock().unwrap().push(p);
    assert_eq!(export_video(&o, Some(&cb), None), ExportResult::Ok);

    let r = probe(&o.dst_path);
    let v = r.video_stream().unwrap();
    assert_eq!((v.codec.as_str(), v.width, v.height), ("av2", 320, 180));
    near(v.frame_rate, 30.0, 0.1, "fps");
    near(r.duration, 3.0, 0.15, "duração");
    let pks = packets(&o.dst_path);
    let video = of_kind(&pks, AVMEDIA_TYPE_VIDEO);
    assert_eq!(video.len(), 90);
    for (i, p) in video.iter().enumerate() {
        near(p.pts, i as f64 / 30.0, 0.002, "pts");
    }
    assert_eq!(video.iter().enumerate().filter(|(_, p)| p.key).map(|(i, _)| i).collect::<Vec<_>>(), [0, 60], "um quadro-chave a cada 2 s");
    assert!(!of_kind(&pks, AVMEDIA_TYPE_AUDIO).is_empty());

    let p = vistos.into_inner().unwrap();
    assert!(p.windows(2).all(|w| w[1] >= w[0]) && *p.last().unwrap() == 100.0, "{p:?}");

    // Um quadro no meio e o último (que o decodificador só solta no fim).
    for (i, sec) in [1.5, 2.9].into_iter().enumerate() {
        let (a, b) = (super::out(&format!("av2-{i}-a.png")), super::out(&format!("av2-{i}-b.png")));
        assert!(extract_frame_png(&o.src_path, &a, sec) && extract_frame_png(&o.dst_path, &b, sec));
        assert_eq!(png_size(&b), (320, 180));
        let q = psnr(&a, &b);
        assert!(q > 28.0, "quadro de {sec} s: {q:.1} dB");
    }
    assert!(extract_frame_jpeg(&o.dst_path, &super::out("av2.jpg"), 2, 90), "miniatura");
}

/// O player abre, pula para depois do segundo quadro-chave e toca até o fim.
#[test]
fn toca_no_player() {
    need_av2!();
    let o = opts("av2-player.mkv", 3.0);
    assert_eq!(export_video(&o, None, None), ExportResult::Ok);
    let ended = Arc::new(AtomicI32::new(0));
    let flag = ended.clone();
    let start = Instant::now();
    let p = Playback::open(
        &o.dst_path,
        ViewSpec { stage_w: 320, stage_h: 180, ..Default::default() },
        Arc::new(move |o| {
            if matches!(o, Out::Ended) {
                flag.store(1, Ordering::Relaxed);
            }
        }),
    );
    p.seek(2.2);
    while ended.load(Ordering::Relaxed) == 0 && start.elapsed() < Duration::from_secs(8) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(ended.load(Ordering::Relaxed), 1, "parou em {:.2} s de 3 s", p.shared.position());
}

/// Um AV2 serve de origem de outra exportação.
#[test]
fn reexporta_em_h264() {
    need_av2!();
    let o = opts("av2-origem.mkv", 1.0);
    assert_eq!(export_video(&o, None, None), ExportResult::Ok);
    let mut o2 = base(&o.dst_path, "de-av2.mp4");
    o2.segments = vec![ExportSegment { start_sec: 0.0, end_sec: 1.0 }];
    assert_eq!(export_video(&o2, None, None), ExportResult::Ok);
    assert_eq!(probe(&o2.dst_path).video_stream().unwrap().codec, "h264");
    assert_eq!(of_kind(&packets(&o2.dst_path), AVMEDIA_TYPE_VIDEO).len(), 30);
}

/// Não é um teste: é o processo do codificador dos outros ([`av2_worker`]), que o abrem.
#[test]
#[ignore]
fn processo_do_codificador() {
    if std::env::var(worker::SERVE).is_err() {
        return;
    }
    assert!(super::dlls());
    #[cfg(windows)]
    if let Some(mb) = std::env::var(worker::LIMIT).ok().and_then(|v| v.parse::<usize>().ok()) {
        worker::limit(mb << 20);
    }
    av2_worker::serve();
}

/// Sem memória para o codificador, a exportação diz isso e o NoOBS continua (a DLL escrevia no
/// endereço 0 e derrubava o programa). Os tetos pegam a abertura e o meio da codificação.
#[cfg(windows)]
#[test]
fn sem_memoria_so_a_exportacao_falha() {
    need_av2!();
    let _um = SEM_MEMORIA.lock().unwrap_or_else(|e| e.into_inner());
    let o = opts("av2-sem-memoria.mkv", 3.0);
    let mut failed = 0;
    for mb in [100, 200, 300, 400, 500, 600] {
        worker::LIMIT_MB.set(Some(mb));
        let r = export_video(&o, None, None);
        eprintln!("teto de {mb} MB: {r:?}");
        assert!(matches!(r, ExportResult::NoMemory | ExportResult::Ok), "teto de {mb} MB: {r:?}");
        failed += usize::from(r == ExportResult::NoMemory);
    }
    worker::LIMIT_MB.set(None);
    assert!(failed > 0, "nenhum teto faltou memória");
    assert_eq!(export_video(&o, None, None), ExportResult::Ok, "com memória, exporta de novo");
}

/// Só um por vez: `waiting_memory` é um só para o programa inteiro.
#[cfg(windows)]
static SEM_MEMORIA: Mutex<()> = Mutex::new(());

/// A memória falta no meio e volta: a exportação avisa que espera, avisa que voltou e sai inteira.
#[cfg(windows)]
#[test]
fn sem_memoria_no_meio_espera_e_continua() {
    need_av2!();
    let _um = SEM_MEMORIA.lock().unwrap_or_else(|e| e.into_inner());
    let o = opts("av2-espera.mkv", 3.0);
    let vistos = Mutex::new(Vec::new());
    let cb = |_: f64| {
        let mut v = vistos.lock().unwrap();
        if v.last() != Some(&waiting_memory()) {
            v.push(waiting_memory());
        }
    };
    worker::SQUEEZE_MS.set(Some(3000));
    let t = Instant::now();
    let r = export_video(&o, Some(&cb), None);
    worker::SQUEEZE_MS.set(None);
    assert_eq!(r, ExportResult::Ok);
    let v = vistos.into_inner().unwrap();
    assert!(v.contains(&true) && v.last() == Some(&false), "{v:?}");
    assert!(t.elapsed() >= Duration::from_secs(3), "não esperou: {:?}", t.elapsed());
    assert_eq!(of_kind(&packets(&o.dst_path), AVMEDIA_TYPE_VIDEO).len(), 90);
}

/// Cancelar durante a espera por memória sai logo.
#[cfg(windows)]
#[test]
fn cancela_esperando_memoria() {
    need_av2!();
    let _um = SEM_MEMORIA.lock().unwrap_or_else(|e| e.into_inner());
    let o = opts("av2-espera-cancelada.mkv", 4.0);
    let flag = AtomicI32::new(0);
    let desde = Mutex::new(None);
    let cb = |_: f64| {
        if waiting_memory() {
            desde.lock().unwrap().get_or_insert(Instant::now());
            flag.store(1, Ordering::Relaxed);
        }
    };
    worker::SQUEEZE_MS.set(Some(60_000));
    let r = export_video(&o, Some(&cb), Some(&flag));
    worker::SQUEEZE_MS.set(None);
    assert_eq!(r, ExportResult::Canceled);
    let t = desde.into_inner().unwrap().expect("não faltou memória").elapsed();
    assert!(t < Duration::from_secs(3), "demorou {t:?} para cancelar");
    assert!(!waiting_memory(), "o aviso ficou ligado");
}

/// Cancelar com quadros presos no encoder sai logo, sem travar ao fechá-lo.
#[test]
fn cancela_no_meio() {
    need_av2!();
    let o = opts("av2-cancelada.mkv", 4.0);
    let flag = AtomicI32::new(0);
    let cb = |p: f64| {
        if p > 1.0 {
            flag.store(1, Ordering::Relaxed);
        }
    };
    assert_eq!(export_video(&o, Some(&cb), Some(&flag)), ExportResult::Canceled);
}
