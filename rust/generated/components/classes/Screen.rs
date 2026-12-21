
/// Um Screen de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    pub id: ComponentId,
}

impl Handle for Screen {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: Screen`): só um Screen.
impl aylis::prelude::FromSender for Screen {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("Screen")).then_some(Self { id })
    }
}

impl Screen {
    pub fn on_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_change"))
    }
    pub fn set_on_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_change", Into::<String>::into(value))
    }
    pub fn on_transparency_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_transparency_change"))
    }
    pub fn set_on_transparency_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_transparency_change", Into::<String>::into(value))
    }
    pub fn on_capture(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_capture"))
    }
    pub fn set_on_capture(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_capture", Into::<String>::into(value))
    }
    pub fn on_session_change(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_session_change"))
    }
    pub fn set_on_session_change(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_session_change", Into::<String>::into(value))
    }
    pub fn cursor_position(self, ui: &mut Ui) -> Result<Option<CursorPosition>, String> {
        let v = handles::try_call(ui, self.id, "cursor_position", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| CursorPosition::from_json(&j)))
    }
    pub fn form_at(self, ui: &mut Ui, x: i64, y: i64) -> Result<Option<ComponentId>, String> {
        let v = handles::try_call(ui, self.id, "form_at", &[x.into(), y.into()])?;
        Ok(v.to_component().ok().flatten())
    }
    pub fn system_transparency(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "system_transparency", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn session_locked(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "session_locked", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn session_connected(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "session_connected", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn capture_monitor(self, ui: &mut Ui, index: i64, max_width: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "capture_monitor", &[index.into(), max_width.into()]).map(|_| ())
    }
    pub fn lock_keys(self, ui: &mut Ui) -> Result<Option<LockKeys>, String> {
        let v = handles::try_call(ui, self.id, "lock_keys", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| LockKeys::from_json(&j)))
    }
    pub fn modifier_keys(self, ui: &mut Ui) -> Result<Option<ModifierKeys>, String> {
        let v = handles::try_call(ui, self.id, "modifier_keys", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| ModifierKeys::from_json(&j)))
    }
    pub fn foreground_fullscreen(self, ui: &mut Ui) -> Result<bool, String> {
        let v = handles::try_call(ui, self.id, "foreground_fullscreen", &[])?;
        Ok(v.to_bool().unwrap_or_default())
    }
    pub fn system_windows(self, ui: &mut Ui) -> Result<Vec<SystemWindow>, String> {
        let v = handles::try_call(ui, self.id, "system_windows", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(SystemWindow::from_json).collect())).unwrap_or_default())
    }
    pub fn capture_system_window(self, ui: &mut Ui, id: i64, max_width: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "capture_system_window", &[id.into(), max_width.into()]).map(|_| ())
    }
    pub fn system_cursor_image(self, ui: &mut Ui, shape: aylis::prelude::CursorShape, size: i64) -> Result<Option<SystemCursorImage>, String> {
        let v = handles::try_call(ui, self.id, "system_cursor_image", &[PropValue::enum_value(shape), size.into()])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| SystemCursorImage::from_json(&j)))
    }
    pub fn system_scale(self, ui: &mut Ui) -> Result<f64, String> {
        let v = handles::try_call(ui, self.id, "system_scale", &[])?;
        Ok(v.to_f64().unwrap_or_default())
    }
    pub fn set_cursor_image(self, ui: &mut Ui, component: impl Handle, rgba: &str, width: i64, height: i64, hot_x: i64, hot_y: i64) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_cursor_image", &[PropValue::Component(Some(component.id())), PropValue::String(rgba.to_string()), width.into(), height.into(), hot_x.into(), hot_y.into()]).map(|_| ())
    }
    pub fn clear_cursor_image(self, ui: &mut Ui, component: impl Handle) -> Result<(), String> {
        handles::try_call(ui, self.id, "clear_cursor_image", &[PropValue::Component(Some(component.id()))]).map(|_| ())
    }
    pub fn count(self, ui: &mut Ui) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "count", &[])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn primary(self, ui: &mut Ui) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "primary", &[])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn monitors(self, ui: &mut Ui) -> Result<Vec<Monitor>, String> {
        let v = handles::try_call(ui, self.id, "monitors", &[])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).and_then(|j| j.as_array().map(|a| a.iter().map(Monitor::from_json).collect())).unwrap_or_default())
    }
    pub fn monitor(self, ui: &mut Ui, index: i64) -> Result<Option<Monitor>, String> {
        let v = handles::try_call(ui, self.id, "monitor", &[index.into()])?;
        Ok(v.to_str().ok().and_then(|t| aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(t).ok()).filter(|j| !j.is_null()).map(|j| Monitor::from_json(&j)))
    }
    pub fn refresh_rate(self, ui: &mut Ui, index: i64) -> Result<f64, String> {
        let v = handles::try_call(ui, self.id, "refresh_rate", &[index.into()])?;
        Ok(v.to_f64().unwrap_or_default())
    }
    pub fn form_monitor(self, ui: &mut Ui, form: &str) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "form_monitor", &[PropValue::String(form.to_string())])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn orientation(self, ui: &mut Ui) -> Result<aylis::prelude::ScreenOrientation, String> {
        let v = handles::try_call(ui, self.id, "orientation", &[])?;
        Ok(v.to_enum::<aylis::prelude::ScreenOrientation>().ok().or_else(|| <aylis::prelude::ScreenOrientation as aylis::prelude::PropEnum>::from_index(0)).expect("enum"))
    }
    pub fn set_orientation(self, ui: &mut Ui, orientation: aylis::prelude::ScreenOrientation) -> Result<(), String> {
        handles::try_call(ui, self.id, "set_orientation", &[PropValue::enum_value(orientation)]).map(|_| ())
    }
}
