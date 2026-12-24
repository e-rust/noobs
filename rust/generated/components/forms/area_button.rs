
/// O form frmAreaButton: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmAreaButton {
    pub form: Form,
    pub wsAreaButton: WindowSettings,
    pub pnlAreaButton: Panel,
    pub data: super::area_button::Data,
}

/// Os componentes do frmAreaButton sem o estado, para o código fora dos handlers
/// (`FrmAreaButton::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmAreaButtonComponents {
    pub form: Form,
    pub wsAreaButton: WindowSettings,
    pub pnlAreaButton: Panel,
}

impl std::ops::Deref for FrmAreaButton {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmAreaButton {
    /// Monta a instância de um frmAreaButton recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            wsAreaButton: WindowSettings { id: handles::resolve(ui, root, "wsAreaButton", "WindowSettings", &mut problems) },
            pnlAreaButton: Panel { id: handles::resolve(ui, root, "pnlAreaButton", "Panel", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmAreaButton não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmAreaButtonComponents {
            form: instance.form,
            wsAreaButton: instance.wsAreaButton,
            pnlAreaButton: instance.pnlAreaButton,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmAreaButton aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmAreaButton chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmAreaButtonComponents> {
        ui.form_components(ui.find_path("frmAreaButton")?)
    }

    /// Cria o frmAreaButton (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmAreaButton")
    }

    /// Cria mais um frmAreaButton dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmAreaButton`, `frmAreaButton2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmAreaButtonComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmAreaButton")?;
        let name = ui.free_name_in(parent, "frmAreaButton");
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

    /// Os componentes de uma instância do frmAreaButton (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmAreaButtonComponents> {
        ui.form_components(root)
    }

    /// O frmAreaButton aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmAreaButton, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmAreaButton> {
        ui.form_instance(ui.find_path("frmAreaButton")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmAreaButton> {
        let form = ui.find_path("frmAreaButton")?;
        ui.form_instance_mut(form)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlAreaButton" => Some(self.pnlAreaButton),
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
            "wsAreaButton" => Some(self.wsAreaButton),
            _ => None,
        }
    }

    /// O WindowSettings que disparou o evento (`None` se o `sender` não é um WindowSettings deste form).
    pub fn sender_as_window_settings(&self, ui: &Ui, sender: ComponentId) -> Option<WindowSettings> {
        self.find_window_settings(ui.name(sender)?)
    }
}
