//! O motor de captura fora do Windows. O motor próprio (D3D11 + WGC + WASAPI) só existe lá;
//! aqui ele ainda não grava: todo pedido de gravação ou de buffer volta com o motivo, e o
//! resto do app (biblioteca, player, exportação, configurações) segue normal.

use crate::engine::{AreaRect, CaptureEngine, CaptureInputs, Event, RecordRequest, StartJob, VideoStats};
use crate::types::{EncoderCaps, RecordingLayout};

fn unsupported() -> String {
    crate::lang::tr("A gravação ainda não existe nesta plataforma.")
}

#[derive(Default)]
pub struct NativeEngine {
    layout: RecordingLayout,
}

impl NativeEngine {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CaptureEngine for NativeEngine {
    fn take_events(&mut self) -> Vec<Event> {
        Vec::new()
    }
    fn encoder_caps(&mut self) -> EncoderCaps {
        EncoderCaps::default()
    }
    fn predict_encoder_id(&mut self) -> String {
        String::new()
    }
    fn is_initialized(&self) -> bool {
        false
    }
    fn ensure_initialized(&mut self) -> Result<(), String> {
        Err(unsupported())
    }
    fn is_recording(&self) -> bool {
        false
    }
    fn is_stopping(&self) -> bool {
        false
    }
    fn stopping_elapsed_ms(&self) -> u64 {
        0
    }
    fn output_path(&self) -> &str {
        ""
    }
    fn current_layout(&self) -> &RecordingLayout {
        &self.layout
    }
    fn video_encoder_id(&self) -> &str {
        ""
    }
    fn app_audio_available(&self) -> bool {
        false
    }
    fn video_stats(&self) -> Option<VideoStats> {
        None
    }
    fn set_source_muted(&self, _source_name: &str, _muted: bool) {}
    fn update_area(&mut self, _ar: AreaRect) -> bool {
        false
    }
    fn build_and_start_recording(&mut self, _req: &RecordRequest, _inputs: &CaptureInputs) -> Result<(), String> {
        Err(unsupported())
    }
    fn begin_recording(&mut self, _req: &RecordRequest, _inputs: &CaptureInputs) -> Result<StartJob, String> {
        Err(unsupported())
    }
    fn complete_recording(&mut self, _req: &RecordRequest, _started: Box<dyn std::any::Any + Send>) -> Result<(), String> {
        Err(unsupported())
    }
    fn set_recording_paused(&mut self, _pause: bool) -> bool {
        false
    }
    fn request_stop(&mut self) {}
    fn force_complete_stop(&mut self) {}
    fn stop_recording(&mut self) -> String {
        String::new()
    }
    fn last_file_duration(&self) -> f64 {
        0.0
    }
    fn is_replay_active(&self) -> bool {
        false
    }
    fn is_replay_saving(&self) -> bool {
        false
    }
    fn build_and_start_replay(&mut self, _dir: &str, _max_sec: i32, _max_mb: i32, _inputs: &CaptureInputs) -> Result<(), String> {
        Err(unsupported())
    }
    fn start_recording_from_replay(&mut self, _output_path: &str) -> bool {
        false
    }
    fn save_replay(&mut self) -> bool {
        false
    }
    fn abort_replay_save(&mut self) {}
    fn stop_replay(&mut self) {}
    fn set_replay_limits(&mut self, _max_sec: i32, _max_mb: i32) {}
}
