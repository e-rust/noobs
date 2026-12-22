//! A conversão do quadro do player na placa de vídeo. No Windows é D3D11; aqui não existe
//! (o `new` dá `None`, e o player converte no processador).

use std::ffi::c_void;

use super::Piece;
use crate::ffi::ffmpeg::AVFrame;

pub struct GpuConv;

impl GpuConv {
    pub fn new(_hw_dev: *mut c_void) -> Option<Self> {
        None
    }

    pub fn render(&mut self, _frame: &AVFrame, _ow: i32, _oh: i32, _pieces: &[Piece], _dst: &mut [u8]) -> Result<(), String> {
        Err("sem conversao na placa nesta plataforma".into())
    }
}
