//! O player tocando de verdade (as duas threads), sem a interface.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::gen::{self, AudioSpec, Spec, VideoSpec};
use super::need_dlls;
use crate::playback::{Out, Playback, ViewSpec};

/// Com o som mais curto que a imagem, o vídeo toca até o fim no tempo dele (o relógio
/// parava no fim do som e cada quadro seguinte esperava 2 s).
#[test]
fn som_mais_curto_toca_ate_o_fim() {
    need_dlls!();
    let e = gen::encode(&Spec {
        seconds: 2.0,
        video: Some(VideoSpec { encoder: "libx264", w: 320, h: 180, fps: 30, bframes: 0, opts: &[("crf", "32"), ("preset", "veryfast")], seed: 0 }),
        audio: vec![AudioSpec { title: "Mix", freq: 0.0 }],
    })
    .unwrap();
    let keep: Vec<_> = gen::all(&e).into_iter().filter(|p| e.streams[p.stream].fps.is_some() || e.sec(p) < 1.2).collect();
    let path = super::out("som_curto.mkv");
    gen::mux(&e, &path, "matroska", &keep, false, true).unwrap();

    let ended = Arc::new(AtomicBool::new(false));
    let flag = ended.clone();
    let view = ViewSpec { stage_w: 320, stage_h: 180, ..Default::default() };
    let start = Instant::now();
    let p = Playback::open(
        &path,
        view,
        Arc::new(move |o| {
            if matches!(o, Out::Ended) {
                flag.store(true, Ordering::Relaxed);
            }
        }),
    );
    while !ended.load(Ordering::Relaxed) && start.elapsed() < Duration::from_secs(6) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(ended.load(Ordering::Relaxed), "parou em {:.2} s de 2 s", p.shared.position());
}
