
/// O form frmPin: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPin {
    pub form: Form,
    pub wsPin: WindowSettings,
    pub imgPin: Image,
    pub recPin: Rectangle,
    pub btnPinClose: Button,
    pub data: super::pin::Data,
}

/// Os componentes do frmPin sem o estado, para o código fora dos handlers
/// (`FrmPin::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPinComponents {
    pub form: Form,
    pub wsPin: WindowSettings,
    pub imgPin: Image,
    pub recPin: Rectangle,
    pub btnPinClose: Button,
}

impl std::ops::Deref for FrmPin {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPin {
    /// Monta a instância de um frmPin recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            wsPin: WindowSettings { id: handles::resolve(ui, root, "wsPin", "WindowSettings", &mut problems) },
            imgPin: Image { id: handles::resolve(ui, root, "imgPin", "Image", &mut problems) },
            recPin: Rectangle { id: handles::resolve(ui, root, "recPin", "Rectangle", &mut problems) },
            btnPinClose: Button { id: handles::resolve(ui, root, "btnPinClose", "Button", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPin não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPinComponents {
            form: instance.form,
            wsPin: instance.wsPin,
            imgPin: instance.imgPin,
            recPin: instance.recPin,
            btnPinClose: instance.btnPinClose,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPin aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPin chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPinComponents> {
        ui.form_components(ui.find_path("frmPin")?)
    }

    /// Cria o frmPin (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPin")
    }

    /// Cria mais um frmPin dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPin`, `frmPin2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPinComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPin")?;
        let name = ui.free_name_in(parent, "frmPin");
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

    /// Os componentes de uma instância do frmPin (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPinComponents> {
        ui.form_components(root)
    }

    /// O frmPin aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPin, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPin> {
        ui.form_instance(ui.find_path("frmPin")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPin> {
        let form = ui.find_path("frmPin")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPinClose" => Some(self.btnPinClose),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgPin" => Some(self.imgPin),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Rectangle deste form com o nome (`None` se não há um Rectangle com ele).
    pub fn find_rectangle(&self, name: &str) -> Option<Rectangle> {
        match name {
            "recPin" => Some(self.recPin),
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
            "wsPin" => Some(self.wsPin),
            _ => None,
        }
    }

    /// O WindowSettings que disparou o evento (`None` se o `sender` não é um WindowSettings deste form).
    pub fn sender_as_window_settings(&self, ui: &Ui, sender: ComponentId) -> Option<WindowSettings> {
        self.find_window_settings(ui.name(sender)?)
    }
}
