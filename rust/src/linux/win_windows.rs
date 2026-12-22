//! As janelas dos outros programas, para gravar uma janela. No Windows, pelo `EnumWindows`;
//! aqui ainda não há lista (no Wayland nem existe: vem do seletor do sistema).

#[derive(Debug, Clone)]
pub struct CaptureWindow {
    pub handle: isize,
    pub title: String,
    pub class_name: String,
    pub exe: String,
    pub spec: String,
    pub width: i32,
    pub height: i32,
}

impl CaptureWindow {
    /// O nome do programa (o executável sem a extensão; sem ele, o título).
    pub fn app_name(&self) -> String {
        let exe = self.exe.rsplit(['/', '\\']).next().unwrap_or(&self.exe);
        let exe = exe.strip_suffix(".exe").unwrap_or(exe);
        if exe.is_empty() { self.title.clone() } else { exe.to_owned() }
    }
}

pub fn capture_window_size(_hwnd: isize) -> Option<(i32, i32)> {
    None
}

pub fn enumerate_capture_windows() -> Vec<CaptureWindow> {
    Vec::new()
}

pub fn capture_window_thumb_rgb(_hwnd: isize, _max_w: i32, _max_h: i32) -> Option<(Vec<u8>, u32, u32)> {
    None
}
