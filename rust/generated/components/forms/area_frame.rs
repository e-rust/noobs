
/// O form frmAreaFrame: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAreaFrame {
    pub form: Form,
    pub wsAreaFrame: WindowSettings,
    pub pnlAreaFrame: Panel,
    pub data: super::area_frame::Data,
}

/// Os componentes do frmAreaFrame sem o estado, para o código fora dos handlers
/// (`FrmAreaFrame::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAreaFrameComponents {
    pub form: Form,
    pub wsAreaFrame: WindowSettings,
    pub pnlAreaFrame: Panel,
}

impl std::ops::Deref for FrmAreaFrame {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAreaFrame {
    /// Monta a instância de um frmAreaFrame recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            wsAreaFrame: WindowSettings { id: handles::resolve(ui, root, "wsAreaFrame", "WindowSettings", &mut problems) },
            pnlAreaFrame: Panel { id: handles::resolve(ui, root, "pnlAreaFrame", "Panel", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAreaFrame não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAreaFrameComponents {
            form: instance.form,
            wsAreaFrame: instance.wsAreaFrame,
            pnlAreaFrame: instance.pnlAreaFrame,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAreaFrame aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAreaFrame chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAreaFrameComponents> {
        ui.form_components(ui.find_path("frmAreaFrame")?)
    }

    /// Cria o frmAreaFrame (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAreaFrame")
    }

    /// Cria mais um frmAreaFrame dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAreaFrame`, `frmAreaFrame2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAreaFrameComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAreaFrame")?;
        let name = ui.free_name_in(parent, "frmAreaFrame");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmAreaFrame (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAreaFrameComponents> {
        ui.form_components(root)
    }

    /// O frmAreaFrame aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAreaFrame, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAreaFrame> {
        ui.form_instance(ui.find_path("frmAreaFrame")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAreaFrame> {
        let form = ui.find_path("frmAreaFrame")?;
        ui.form_instance_mut(form)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlAreaFrame" => Some(self.pnlAreaFrame),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O WindowSettings deste form com o nome (`None` se não há um WindowSettings com ele).
    pub fn find_window_settings(&self, name: &str) -> Option<WindowSettings> {
        match name {
            "wsAreaFrame" => Some(self.wsAreaFrame),
            _ => None,
        }
    }

    /// O WindowSettings que disparou o evento (`None` se o `sender` não é um WindowSettings deste form).
    pub fn sender_as_window_settings(&self, ui: &Ui, sender: ComponentId) -> Option<WindowSettings> {
        self.find_window_settings(ui.name(sender)?)
    }
}
