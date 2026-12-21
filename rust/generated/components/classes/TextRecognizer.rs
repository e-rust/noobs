
/// Um TextRecognizer de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRecognizer {
    pub id: ComponentId,
}

impl Handle for TextRecognizer {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: TextRecognizer`): só um TextRecognizer.
impl aylis::prelude::FromSender for TextRecognizer {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("TextRecognizer")).then_some(Self { id })
    }
}

impl TextRecognizer {
    pub fn provider(self, ui: &Ui) -> Option<ComponentId> {
        handles::read_ref(ui, self.id, "provider")
    }
    pub fn set_provider(self, ui: &mut Ui, value: impl Into<handles::Ref>) {
        handles::write(ui, self.id, "provider", Into::<handles::Ref>::into(value))
    }
    pub fn language(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "language"))
    }
    pub fn set_language(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "language", Into::<String>::into(value))
    }
    pub fn on_recognized(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_recognized"))
    }
    pub fn set_on_recognized(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_recognized", Into::<String>::into(value))
    }
    pub fn on_error(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_error"))
    }
    pub fn set_on_error(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_error", Into::<String>::into(value))
    }
    pub fn recognize(self, ui: &mut Ui, image: &str) -> Result<i64, String> {
        let v = handles::try_call(ui, self.id, "recognize", &[PropValue::String(image.to_string())])?;
        Ok(v.to_i64().unwrap_or_default())
    }
    pub fn languages(self, ui: &mut Ui) -> Result<Vec<String>, String> {
        let v = handles::try_call(ui, self.id, "languages", &[])?;
        Ok(v.to_str().unwrap_or_default().split(';').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect())
    }
}
