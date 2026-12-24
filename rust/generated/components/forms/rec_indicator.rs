
/// O form frmRecIndicator: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmRecIndicator {
    pub form: Form,
    pub wsRec: WindowSettings,
    pub pnlRec: Panel,
    pub recPill: Rectangle,
    pub elpDot: Ellipse,
    pub recPauseLeft: Rectangle,
    pub recPauseRight: Rectangle,
    pub lblRecTime: Label,
    pub data: super::rec_indicator::Data,
}

/// Os componentes do frmRecIndicator sem o estado, para o código fora dos handlers
/// (`FrmRecIndicator::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmRecIndicatorComponents {
    pub form: Form,
    pub wsRec: WindowSettings,
    pub pnlRec: Panel,
    pub recPill: Rectangle,
    pub elpDot: Ellipse,
    pub recPauseLeft: Rectangle,
    pub recPauseRight: Rectangle,
    pub lblRecTime: Label,
}

impl std::ops::Deref for FrmRecIndicator {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmRecIndicator {
    /// Monta a instância de um frmRecIndicator recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            wsRec: WindowSettings { id: handles::resolve(ui, root, "wsRec", "WindowSettings", &mut problems) },
            pnlRec: Panel { id: handles::resolve(ui, root, "pnlRec", "Panel", &mut problems) },
            recPill: Rectangle { id: handles::resolve(ui, root, "recPill", "Rectangle", &mut problems) },
            elpDot: Ellipse { id: handles::resolve(ui, root, "elpDot", "Ellipse", &mut problems) },
            recPauseLeft: Rectangle { id: handles::resolve(ui, root, "recPauseLeft", "Rectangle", &mut problems) },
            recPauseRight: Rectangle { id: handles::resolve(ui, root, "recPauseRight", "Rectangle", &mut problems) },
            lblRecTime: Label { id: handles::resolve(ui, root, "lblRecTime", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmRecIndicator não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmRecIndicatorComponents {
            form: instance.form,
            wsRec: instance.wsRec,
            pnlRec: instance.pnlRec,
            recPill: instance.recPill,
            elpDot: instance.elpDot,
            recPauseLeft: instance.recPauseLeft,
            recPauseRight: instance.recPauseRight,
            lblRecTime: instance.lblRecTime,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmRecIndicator aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmRecIndicator chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmRecIndicatorComponents> {
        ui.form_components(ui.find_path("frmRecIndicator")?)
    }

    /// Cria o frmRecIndicator (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmRecIndicator")
    }

    /// Cria mais um frmRecIndicator dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmRecIndicator`, `frmRecIndicator2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmRecIndicatorComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmRecIndicator")?;
        let name = ui.free_name_in(parent, "frmRecIndicator");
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

    /// Os componentes de uma instância do frmRecIndicator (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmRecIndicatorComponents> {
        ui.form_components(root)
    }

    /// O frmRecIndicator aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmRecIndicator, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmRecIndicator> {
        ui.form_instance(ui.find_path("frmRecIndicator")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmRecIndicator> {
        let form = ui.find_path("frmRecIndicator")?;
        ui.form_instance_mut(form)
    }

    /// O Ellipse deste form com o nome (`None` se não há um Ellipse com ele).
    pub fn find_ellipse(&self, name: &str) -> Option<Ellipse> {
        match name {
            "elpDot" => Some(self.elpDot),
            _ => None,
        }
    }

    /// O Ellipse que disparou o evento (`None` se o `sender` não é um Ellipse deste form).
    pub fn sender_as_ellipse(&self, ui: &Ui, sender: ComponentId) -> Option<Ellipse> {
        self.find_ellipse(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblRecTime" => Some(self.lblRecTime),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlRec" => Some(self.pnlRec),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Rectangle deste form com o nome (`None` se não há um Rectangle com ele).
    pub fn find_rectangle(&self, name: &str) -> Option<Rectangle> {
        match name {
            "recPill" => Some(self.recPill),
            "recPauseLeft" => Some(self.recPauseLeft),
            "recPauseRight" => Some(self.recPauseRight),
            _ => None,
        }
    }

    /// O Rectangle que disparou o evento (`None` se o `sender` não é um Rectangle deste form).
    pub fn sender_as_rectangle(&self, ui: &Ui, sender: ComponentId) -> Option<Rectangle> {
        self.find_rectangle(ui.name(sender)?)
    }

    /// O WindowSettings deste form com o nome (`None` se não há um WindowSettings com ele).
    pub fn find_window_settings(&self, name: &str) -> Option<WindowSettings> {
        match name {
            "wsRec" => Some(self.wsRec),
            _ => None,
        }
    }

    /// O WindowSettings que disparou o evento (`None` se o `sender` não é um WindowSettings deste form).
    pub fn sender_as_window_settings(&self, ui: &Ui, sender: ComponentId) -> Option<WindowSettings> {
        self.find_window_settings(ui.name(sender)?)
    }
}
