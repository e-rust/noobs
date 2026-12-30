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
