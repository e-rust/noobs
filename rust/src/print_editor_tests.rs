//! O editor do print de verdade (o form do Aylis sem janela): o mouse e o teclado entram
//! pelo `Ui`, como na tela, e a imagem final sai do desenho (`render_rgba`).

use super::*;
use aylis::headless::Headless;

static DONE: std::sync::Mutex<Vec<Option<ShotDone>>> = std::sync::Mutex::new(Vec::new());

fn on_done(d: Option<ShotDone>) {
    DONE.lock().unwrap().push(d);
}

fn take_done() -> Vec<Option<ShotDone>> {
    crate::mainthread::drain();
    std::mem::take(&mut *DONE.lock().unwrap())
}

/// O cinza do print de teste.
const GRAY: u8 = 128;
const W: i32 = 1200;
const H: i32 = 900;

/// O editor aberto num print cinza de 1200×900, com a área de trabalho virtual começando em
/// (-1920, 0) (um monitor à esquerda do principal).
struct Ed {
    h: Headless,
    form: ComponentId,
}

impl Ed {
    fn open() -> Ed {
        Ed::open_at(None)
    }

    /// O editor aberto com a área `preset` (coordenadas de tela) já escolhida.
    fn open_at(preset: Option<AreaRect>) -> Ed {
        take_done();
        with(|s| *s = State::default());
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        let mut h = app.headless();
        with(|s| {
            s.open = true;
            s.on_shot = Some(on_done);
        });
        let rgba: Vec<u8> = (0..W * H).flat_map(|_| [GRAY, GRAY, GRAY, 255]).collect();
        let form = open(&mut h.ui, rgba, W, H, (-1920, 0), 1.0, preset).expect("o editor abre");
        h.set_form(form);
        h.settle();
        Ed { h, form }
    }

    /// A edição de um print salvo dentro de uma janela de 1200×900 (`form`), que manda o
    /// teclado para ela como a do NoOBS. O teste segue no estado da edição.
    fn edit(rgba: Vec<u8>, w: i32, h: i32) -> Ed {
        take_done();
        WHICH.set(EDIT);
        with(|s| *s = State::default());
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        let mut hl = app.headless();
        let form = hl.ui.create("Form", None).unwrap();
        hl.ui.control_mut(form).unwrap().set_size(W as f32, H as f32);
        hl.ui.on(form, "on_key_down", |ui, _, args| {
            if let EventArgs::Key(k) = args {
                edit_key(ui, k);
            }
        });
        hl.ui.show_owned(form, None).unwrap();
        hl.set_form(form);
        hl.settle();
        with(|s| {
            s.open = true;
            s.on_shot = Some(on_done);
        });
        open_edit(&mut hl.ui, form, rgba, w, h).expect("a edição abre");
        hl.settle();
        Ed { h: hl, form }
    }

    fn ev(x: f32, y: f32, button: PointerButton) -> PointerEvent {
        PointerEvent { position: PointF::new(x, y), button, click_count: 1, ..Default::default() }
    }

    /// O mouse em (`x`, `y`) do editor, na posição da janela: a edição começa abaixo da barra
    /// de título.
    fn at(&self, x: f32, y: f32) -> PointerEvent {
        let o = with(|s| s.form).and_then(|f| self.h.ui.absolute_rect(f)).map_or(PointF::ZERO, |r| PointF::new(r.x, r.y));
        Self::ev(x + o.x, y + o.y, PointerButton::Primary)
    }

    fn down(&mut self, x: f32, y: f32) {
        let ev = self.at(x, y);
        self.h.ui.pointer_move(self.form, ev);
        let ev = self.at(x, y);
        self.h.ui.pointer_down(self.form, ev);
        self.h.settle();
    }

    fn mv(&mut self, x: f32, y: f32) {
        let ev = self.at(x, y);
        self.h.ui.pointer_move(self.form, ev);
        self.h.settle();
    }

    fn up(&mut self, x: f32, y: f32) {
        let ev = self.at(x, y);
        self.h.ui.pointer_up(self.form, ev);
        self.h.settle();
    }

    fn drag(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.down(from.0, from.1);
        self.mv((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        self.mv(to.0, to.1);
        self.up(to.0, to.1);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.down(x, y);
        self.up(x, y);
    }

    fn wheel(&mut self, notches: i32) {
        let at = with(|s| s.sel.map_or(PointF::new(10.0, 10.0), |r| r.center()));
        self.h.ui.wheel(self.form, WheelEvent { position: at, delta: PointF::new(0.0, notches as f32 * WHEEL_LINE), lines: true, ..Default::default() });
        self.h.settle();
    }

    fn key(&mut self, key: Key) {
        self.h.press(key);
    }

    fn ctrl(&mut self, c: char) {
        self.h.press_with(KeyEvent { key: Key::Char(c), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
    }

    /// Fecha com o Esc: o primeiro só solta a ferramenta, se houver uma.
    fn close(&mut self) {
        self.key(Key::Escape);
        if with(|s| s.open && s.editing) {
            self.key(Key::Escape);
        }
    }

    fn ctrl_shift(&mut self, c: char) {
        self.h.press_with(KeyEvent { key: Key::Char(c), modifiers: Modifiers { ctrl: true, shift: true, ..Default::default() }, ..Default::default() });
    }

    /// Clica no botão `b` da barra (as cores e a faixa de matizes: abre o seletor antes).
    fn button(&mut self, b: ShotButton) {
        if matches!(b, ShotButton::Color(_) | ShotButton::Hue | ShotButton::Opacity) && !with(|s| s.picker) {
            self.button(ShotButton::ColorMenu);
        }
        let c = with(|s| s.bar.as_ref().and_then(|bar| bar.button(b))).expect("o botão na barra").center();
        self.click(c.x, c.y);
    }

    fn marks(&self) -> Vec<an::Mark> {
        with(|s| s.items.iter().filter_map(|i| if let Item::Mark(m) = i { Some(m.clone()) } else { None }).collect())
    }

    fn texts(&self) -> Vec<TextMark> {
        with(|s| s.items.iter().filter_map(|i| if let Item::Text(t) = i { Some(*t) } else { None }).collect())
    }
}

fn arrow(x1: f32, y1: f32, x2: f32, y2: f32, width: f32) -> an::Mark {
    an::Mark::Arrow(an::Arrow { x1, y1, x2, y2, width, color: an::COLOR })
}

/// O pixel (x, y) da imagem RGBA `w` de largura.
fn px(d: &ShotDone, x: i32, y: i32) -> (u8, u8, u8) {
    let i = ((y * d.area.w + x) * 4) as usize;
    (d.rgba[i], d.rgba[i + 1], d.rgba[i + 2])
}

/// Com o Shift, a área se encaixa na janela (ou na parte dela) sob o mouse: o clique escolhe,
/// soltar o Shift desfaz e a roda vai da parte para a janela. Com
/// uma área escolhida, o Shift não mexe nela; o Shift+clique fora dela troca pela janela. O
/// Shift do evento sem a tecla descida neste print (o de um Shift+Enter do print anterior, que
/// subiu em outra janela) não conta.
#[test]
fn shift_encaixa_na_janela() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    let r = |x: i32, y: i32, w: i32, h: i32| AreaRect { x: x - 1920, y, w, h };
    with(|s| {
        s.windows = vec![
            SnapWindow { rect: r(100, 100, 400, 300), parts: vec![r(100, 140, 400, 260)], desktop: false },
            SnapWindow { rect: r(-50, 0, 900, 700), parts: Vec::new(), desktop: false },
        ]
    });
    let sh = |x: f32, y: f32| PointerEvent { modifiers: Modifiers { shift: true, ..Default::default() }, ..Ed::ev(x, y, PointerButton::Primary) };
    let shift_key = |e: &mut Ed, down: bool| {
        let k = KeyEvent { key: Key::Shift, modifiers: Modifiers { shift: down, ..Default::default() }, ..Default::default() };
        if down {
            e.h.ui.key_down(e.form, k);
        } else {
            e.h.ui.key_up(e.form, k);
        }
        e.h.settle();
    };
    let (window, part, back) = (RectF::new(100.0, 100.0, 400.0, 300.0), RectF::new(100.0, 140.0, 400.0, 260.0), RectF::new(0.0, 0.0, 850.0, 700.0));
    let state = || with(|s| (s.sel, s.editing));

    e.mv(200.0, 200.0);
    assert_eq!(state(), (None, false), "sem o Shift, nada");
    e.h.ui.pointer_move(e.form, sh(200.0, 200.0));
    assert_eq!(state(), (None, false), "o Shift preso de antes do print não conta");
    shift_key(&mut e, true);
    assert_eq!(state(), (Some(part), false), "a descida do Shift já encaixa");
    e.wheel(1);
    assert_eq!(state(), (Some(window), false), "a roda sobe para a janela");
    e.wheel(-1);
    e.h.ui.pointer_move(e.form, sh(200.0, 110.0));
    assert_eq!(state(), (Some(window), false), "na barra de título, a janela");
    e.h.ui.pointer_move(e.form, sh(20.0, 600.0));
    assert_eq!(state(), (Some(back), false), "sem sair da tela");
    shift_key(&mut e, false);
    assert_eq!(state(), (None, false), "soltou o Shift");

    // O clique escolhe, mesmo com a mão tremendo.
    shift_key(&mut e, true);
    e.h.ui.pointer_move(e.form, sh(200.0, 200.0));
    e.h.ui.pointer_down(e.form, sh(200.0, 200.0));
    e.h.ui.pointer_move(e.form, sh(202.0, 201.0));
    e.h.ui.pointer_up(e.form, sh(202.0, 201.0));
    assert_eq!(state(), (Some(part), true));

    // Escolhida a área, o Shift não mexe nela, nem passando por outra janela.
    shift_key(&mut e, false);
    shift_key(&mut e, true);
    e.h.ui.pointer_move(e.form, sh(700.0, 600.0));
    assert_eq!(state(), (Some(part), true));
    // O Shift+clique fora dela troca pela janela clicada.
    e.h.ui.pointer_down(e.form, sh(700.0, 600.0));
    e.h.ui.pointer_up(e.form, sh(700.0, 600.0));
    assert_eq!(state(), (Some(back), true));

    // Shift+arrastar fora da área e fora de toda janela: uma área livre.
    e.h.ui.pointer_move(e.form, sh(860.0, 720.0));
    e.h.ui.pointer_down(e.form, sh(860.0, 720.0));
    e.h.ui.pointer_move(e.form, sh(960.0, 770.0));
    e.h.ui.pointer_up(e.form, sh(960.0, 770.0));
    assert_eq!(state(), (Some(RectF::new(860.0, 720.0, 100.0, 50.0)), true));
}

/// Shift+arrastar junta numa área só as janelas (ou as partes) dentro do retângulo do arrasto,
/// e recolher tira o que saiu dele; a área de trabalho vazia não entra, nem a do começo. Sem
/// nenhuma janela, nada muda. Com a área escolhida, o Shift+clique dentro dela escolhe a janela
/// de dentro.
#[test]
fn shift_arrastar_junta_as_janelas() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    let r = |x: i32, y: i32, w: i32, h: i32| AreaRect { x: x - 1920, y, w, h };
    with(|s| {
        s.windows = vec![
            SnapWindow { rect: r(100, 100, 200, 200), parts: vec![r(100, 140, 200, 160)], desktop: false },
            SnapWindow { rect: r(400, 100, 200, 200), parts: Vec::new(), desktop: false },
            SnapWindow { rect: r(0, 0, 1900, 1000), parts: Vec::new(), desktop: true },
        ]
    });
    let sh = |x: f32, y: f32| PointerEvent { modifiers: Modifiers { shift: true, ..Default::default() }, ..Ed::ev(x, y, PointerButton::Primary) };
    let k = KeyEvent { key: Key::Shift, modifiers: Modifiers { shift: true, ..Default::default() }, ..Default::default() };
    e.h.ui.key_down(e.form, k);
    e.h.settle();
    let state = || with(|s| (s.sel, s.editing));

    // Da parte da primeira janela até a segunda, passando pela área de trabalho.
    e.h.ui.pointer_move(e.form, sh(150.0, 200.0));
    assert_eq!(state(), (Some(RectF::new(100.0, 140.0, 200.0, 160.0)), false));
    e.h.ui.pointer_down(e.form, sh(150.0, 200.0));
    e.h.ui.pointer_move(e.form, sh(350.0, 200.0));
    assert_eq!(state(), (Some(RectF::new(100.0, 140.0, 200.0, 160.0)), false), "o vão entre elas não entra");
    e.h.ui.pointer_move(e.form, sh(450.0, 150.0));
    let both = RectF::new(100.0, 100.0, 500.0, 200.0);
    assert_eq!(state(), (Some(both), false));
    e.h.ui.pointer_move(e.form, sh(250.0, 200.0));
    assert_eq!(state(), (Some(RectF::new(100.0, 140.0, 200.0, 160.0)), false), "recolher tira a segunda");
    e.h.ui.pointer_move(e.form, sh(450.0, 150.0));
    e.h.ui.pointer_move(e.form, sh(450.0, 600.0));
    e.h.ui.pointer_up(e.form, sh(450.0, 600.0));
    assert_eq!(state(), (Some(both), true));

    // Escolhida a junção, o Shift+clique dentro dela escolhe a janela de dentro.
    e.h.ui.pointer_down(e.form, sh(450.0, 150.0));
    e.h.ui.pointer_up(e.form, sh(450.0, 150.0));
    assert_eq!(state(), (Some(RectF::new(400.0, 100.0, 200.0, 200.0)), true));
    // Sem o Shift e sem ferramenta, arrastar dentro dela move a área.
    with(|s| s.tool = None);
    let ev = |x: f32, y: f32| Ed::ev(x, y, PointerButton::Primary);
    e.h.ui.pointer_down(e.form, ev(450.0, 150.0));
    e.h.ui.pointer_move(e.form, ev(460.0, 160.0));
    e.h.ui.pointer_up(e.form, ev(460.0, 160.0));
    assert_eq!(state(), (Some(RectF::new(410.0, 110.0, 200.0, 200.0)), true));

    // Começando na área de trabalho: só a janela do caminho, sem o monitor.
    let mut e = Ed::open();
    with(|s| {
        s.windows = vec![
            SnapWindow { rect: r(400, 100, 200, 200), parts: Vec::new(), desktop: false },
            SnapWindow { rect: r(0, 0, 1900, 1000), parts: Vec::new(), desktop: true },
        ]
    });
    e.h.ui.key_down(e.form, k);
    e.h.settle();
    e.h.ui.pointer_move(e.form, sh(800.0, 600.0));
    e.h.ui.pointer_down(e.form, sh(800.0, 600.0));
    e.h.ui.pointer_move(e.form, sh(700.0, 500.0));
    assert_eq!(state(), (None, false), "nada ainda");
    e.h.ui.pointer_move(e.form, sh(500.0, 200.0));
    e.h.ui.pointer_up(e.form, sh(500.0, 200.0));
    assert_eq!(state(), (Some(RectF::new(400.0, 100.0, 200.0, 200.0)), true));

    // Só área de trabalho no caminho: nada escolhido.
    let mut e = Ed::open();
    with(|s| s.windows = vec![SnapWindow { rect: r(0, 0, 1900, 1000), parts: Vec::new(), desktop: true }]);
    e.h.ui.key_down(e.form, k);
    e.h.settle();
    e.h.ui.pointer_move(e.form, sh(800.0, 600.0));
    e.h.ui.pointer_down(e.form, sh(800.0, 600.0));
    e.h.ui.pointer_move(e.form, sh(700.0, 500.0));
    e.h.ui.pointer_up(e.form, sh(700.0, 500.0));
    assert_eq!(state(), (None, false));
}

/// Soltar a seleção não termina: a área fica com a barra. Arrastar dentro dela faz uma seta
/// (do ponto inicial ao final), com a espessura da roda; Salvar devolve a área em
/// coordenadas de tela e a imagem dela: o print nítido (sem o escurecido) com a seta.
#[test]
fn seleciona_desenha_seta_e_salva() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (500.0, 400.0));
    assert!(with(|s| s.editing), "a área ficou, esperando");
    assert_eq!(with(|s| s.sel), Some(RectF::new(100.0, 100.0, 400.0, 300.0)));
    assert!(take_done().is_empty(), "nada entregue ainda");
    assert!(e.h.ui.control(with(|s| s.bar_id).unwrap()).is_some_and(|c| c.visible()), "a barra aparece");

    // Seta: roda +3 durante o arrasto (a seta em andamento acompanha).
    e.down(150.0, 150.0);
    e.mv(300.0, 220.0);
    e.wheel(3);
    assert_eq!(with(|s| s.drawing.map(|a| a.width)), Some(an::WIDTH_DEFAULT + 3.0));
    e.mv(320.0, 230.0);
    e.up(320.0, 230.0);
    // Um clique sem arrasto não vira seta.
    e.drag((200.0, 300.0), (201.0, 301.0));
    assert_eq!(e.marks(), vec![arrow(150.0, 150.0, 320.0, 230.0, an::WIDTH_DEFAULT + 3.0)]);
    assert_eq!(with(|s| s.sel), Some(RectF::new(100.0, 100.0, 400.0, 300.0)), "desenhar não mexe na área");
    // A roda não passa dos limites.
    e.wheel(-100);
    assert_eq!(with(|s| s.width), an::WIDTH_MIN);
    e.wheel(100);
    assert_eq!(with(|s| s.width), an::WIDTH_MAX);

    e.button(ShotButton::Save);
    let done = take_done();
    assert_eq!(done.len(), 1);
    let d = done[0].clone().expect("salvo");
    assert_eq!(d.action, ShotAction::Save);
    assert_eq!(d.area, AreaRect { x: 100 - 1920, y: 100, w: 400, h: 300 });
    assert_eq!(d.rgba.len(), 400 * 300 * 4);
    // O meio do corpo da seta (235, 190) é vermelho; longe dela, o print como estava (nem
    // escurecido, nem com a borda ou as alças).
    let (r, g, b) = px(&d, 235 - 100, 190 - 100);
    assert!(r > 180 && g < 100 && b < 100, "a seta: {:?}", (r, g, b));
    assert_eq!(px(&d, 300, 250), (GRAY, GRAY, GRAY), "o print, nítido");
    assert_eq!(px(&d, 0, 0), (GRAY, GRAY, GRAY), "sem a borda nem as alças");
    assert!(!is_active() && with(|s| s.form.is_none() && s.on_shot.is_none()), "fechou");
}

/// Arrastar fora da área escolhe outra (as marcas ficam); só um clique fora devolve a de
/// antes. O fundo da barra não começa outra seleção. Copiar pelo botão, Enter salva, Esc
/// cancela.
#[test]
fn refaz_a_area_copia_e_cancela() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (300.0, 300.0));
    e.drag((150.0, 150.0), (250.0, 200.0)); // uma seta
    e.drag((600.0, 500.0), (601.0, 500.0)); // clique fora: a área de antes volta
    assert!(with(|s| s.editing));
    assert_eq!(with(|s| s.sel), Some(RectF::new(100.0, 100.0, 200.0, 200.0)));
    e.drag((50.0, 60.0), (700.0, 600.0)); // outra área, maior
    assert_eq!(with(|s| s.sel), Some(RectF::new(50.0, 60.0, 650.0, 540.0)));
    assert_eq!(e.marks().len(), 1, "a seta continua");

    let bar = with(|s| s.bar.as_ref().map(|b| b.rect)).expect("barra");
    e.click(bar.x + 1.0, bar.y + 1.0);
    assert_eq!(with(|s| s.sel), Some(RectF::new(50.0, 60.0, 650.0, 540.0)), "o fundo da barra não mexe na área");

    e.button(ShotButton::Copy);
    let d = take_done().pop().flatten().expect("copiado");
    assert_eq!(d.action, ShotAction::Copy);
    assert_eq!(d.area, AreaRect { x: 50 - 1920, y: 60, w: 650, h: 540 });

    // Enter salva; antes de escolher a área, Enter não faz nada.
    let mut e = Ed::open();
    e.key(Key::Enter);
    assert!(take_done().is_empty());
    e.drag((10.0, 10.0), (210.0, 110.0));
    e.key(Key::Enter);
    assert_eq!(take_done().pop().flatten().map(|d| d.action), Some(ShotAction::Save));

    // Shift+Enter e o botão "Salvar e abrir": salvar e abrir no visualizador.
    let mut e = Ed::open();
    e.drag((10.0, 10.0), (210.0, 110.0));
    e.h.press_with(KeyEvent { key: Key::Enter, modifiers: Modifiers { shift: true, ..Default::default() }, ..Default::default() });
    assert_eq!(take_done().pop().flatten().map(|d| d.action), Some(ShotAction::SaveOpen));
    let mut e = Ed::open();
    e.drag((10.0, 10.0), (210.0, 110.0));
    e.button(ShotButton::SaveOpen);
    assert_eq!(take_done().pop().flatten().map(|d| d.action), Some(ShotAction::SaveOpen));

    // Esc com uma ferramenta: solta ela (o modo de arrastar); o segundo cancela (None).
    let mut e = Ed::open();
    e.drag((10.0, 10.0), (210.0, 110.0));
    assert_eq!(with(|s| s.tool), Some(Tool::Arrow));
    e.key(Key::Escape);
    assert!(take_done().is_empty() && with(|s| s.tool.is_none() && s.open), "o primeiro Esc só solta a ferramenta");
    e.drag((50.0, 50.0), (80.0, 60.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(40.0, 20.0, 200.0, 100.0)), "sem ferramenta, arrastar move a área");
    e.key(Key::Escape);
    let done = take_done();
    assert!(done.len() == 1 && done[0].is_none(), "cancelado: {done:?}");
    // Solta pelo Esc, a ferramenta continua a do próximo print.
    let mut e = Ed::open();
    assert_eq!(with(|s| s.tool), Some(Tool::Arrow), "a seta volta no próximo print");
    e.key(Key::Escape);
    take_done();

    // O botão direito antes de escolher a área cancela; com a área, abre o seletor de cores
    // no ponto do clique, sem cancelar.
    let mut e = Ed::open();
    e.h.ui.pointer_down(e.form, Ed::ev(400.0, 400.0, PointerButton::Secondary));
    e.h.ui.pointer_up(e.form, Ed::ev(400.0, 400.0, PointerButton::Secondary));
    e.h.settle();
    let done = take_done();
    assert!(done.len() == 1 && done[0].is_none(), "o botão direito cancela: {done:?}");
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.h.ui.pointer_down(e.form, Ed::ev(300.0, 200.0, PointerButton::Secondary));
    e.h.ui.pointer_up(e.form, Ed::ev(300.0, 200.0, PointerButton::Secondary));
    e.h.settle();
    assert!(take_done().is_empty() && with(|s| s.picker), "o seletor abriu");
    let picker = with(|s| s.bar.as_ref().and_then(|b| b.picker)).expect("o seletor");
    assert_eq!((picker.x, picker.y), (300.0, 200.0), "no ponto do clique");
    let c = with(|s| s.bar.as_ref().and_then(|b| b.button(ShotButton::Color(3)))).expect("uma cor");
    e.click(c.center().x, c.center().y);
    assert_eq!(with(|s| (s.color, s.picker)), (an::PALETTE[3], false), "escolher a cor fecha");
    e.close();
    take_done();
}

/// Com uma ferramenta, a borda desenha (por dentro, em cima e uns pixels para fora) em vez de
/// mudar o tamanho da área; só as alças puxam.
#[test]
fn com_ferramenta_a_borda_desenha() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    let sel = RectF::new(100.0, 100.0, 600.0, 400.0);
    assert_eq!(with(|s| s.tool), Some(Tool::Arrow));
    let w = an::WIDTH_DEFAULT;
    e.drag((103.0, 200.0), (200.0, 250.0)); // por dentro, rente à esquerda
    e.drag((250.0, 95.0), (300.0, 200.0)); // 5 px para fora, em cima: começa na borda
    e.drag((704.0, 400.0), (600.0, 350.0)); // 4 px para fora, à direita
    assert_eq!(with(|s| s.sel), Some(sel), "a área fica como estava");
    assert_eq!(e.marks(), vec![arrow(103.0, 200.0, 200.0, 250.0, w), arrow(250.0, 100.0, 300.0, 200.0, w), arrow(699.0, 400.0, 600.0, 350.0, w)]);
    assert_eq!(cursor_at(PointF::new(103.0, 200.0)), "crosshair", "o cursor é o da ferramenta");
    assert_ne!(cursor_at(PointF::new(700.0, 500.0)), "crosshair", "na alça, o de puxar");

    // A alça do meio da esquerda ainda puxa.
    e.drag((101.0, 300.0), (151.0, 300.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(150.0, 100.0, 550.0, 400.0)));
    assert_eq!(e.marks().len(), 3, "puxar a alça não desenha");
    e.close();
    take_done();
}

/// Sem ferramenta, a borda fora das alças também não muda o tamanho: arrastar move a área.
#[test]
fn sem_ferramenta_a_borda_move() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Arrow)); // a ativa: solta
    assert_eq!(with(|s| s.tool), None);
    // A borda de cima, longe do meio e dos cantos, uns pixels para fora.
    e.drag((200.0, 95.0), (200.0, 125.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(100.0, 130.0, 600.0, 400.0)));
    // A da direita, perto de baixo.
    e.drag((700.0, 450.0), (650.0, 450.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(50.0, 130.0, 600.0, 400.0)));
    // A alça do canto puxa os dois lados.
    e.drag((650.0, 530.0), (600.0, 500.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(50.0, 130.0, 550.0, 370.0)));
    assert!(e.marks().is_empty(), "nada disso desenha");
    e.close();
    take_done();
}

/// A cor: a barra mostra só a atual; clicar nela abre o seletor (as cores prontas e a faixa
/// de matizes). Escolher fecha; Esc e clicar fora também fecham, sem cancelar o print nem
/// desenhar; a faixa dá a cor do ponto (o arrasto acompanha).
#[test]
fn seletor_de_cores() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    let colors = || with(|s| s.bar.as_ref().map_or(0, |b| b.buttons.iter().filter(|(k, _)| matches!(k, ShotButton::Color(_))).count()));
    assert_eq!(colors(), 0, "fechado: só a cor atual");
    e.button(ShotButton::ColorMenu);
    assert_eq!((with(|s| s.picker), colors()), (true, an::PALETTE.len()));
    e.button(ShotButton::Color(7));
    assert_eq!(with(|s| (s.color, s.picker)), (an::PALETTE[7], false));

    // Esc com o seletor aberto: só fecha ele.
    e.button(ShotButton::ColorMenu);
    e.key(Key::Escape);
    assert!(with(|s| !s.picker && s.open), "o print continua");

    // Arrastar na área com o seletor aberto: só fecha (nada desenhado, a área fica).
    e.button(ShotButton::ColorMenu);
    e.drag((200.0, 200.0), (400.0, 300.0));
    assert!(with(|s| !s.picker) && e.marks().is_empty());
    assert_eq!(with(|s| s.sel), Some(RectF::new(100.0, 100.0, 600.0, 400.0)));

    // A faixa de matizes: o começo é vermelho; arrastado até o meio, ciano.
    e.button(ShotButton::ColorMenu);
    let hue = with(|s| s.bar.as_ref().and_then(|b| b.button(ShotButton::Hue))).expect("faixa");
    let (y, mid) = (hue.center().y, hue.x + (hue.width - 1.0) / 2.0);
    e.down(hue.x, y);
    assert_eq!(with(|s| s.color), an::hsv(0.0, 0.85, 0.95));
    e.mv(mid, y);
    e.up(mid, y);
    let c = with(|s| s.color);
    assert!((c >> 16) & 0xFF < 0x40 && (c & 0xFF) > 0xC0 && (c >> 8) & 0xFF > 0xC0, "ciano: {c:08X}");
    assert!(!with(|s| s.picker), "soltar fecha o seletor");
    e.close();
    take_done();
}

/// Arrasta a barra da opacidade (abre o seletor, se fechado) até `percent`; o seletor fica.
fn slide_opacity(e: &mut Ed, percent: i32) {
    if !with(|s| s.picker) {
        e.button(ShotButton::ColorMenu);
    }
    let r = with(|s| s.bar.as_ref().and_then(|b| b.button(ShotButton::Opacity))).expect("a barra da opacidade");
    let y = r.center().y;
    e.down(r.center().x, y);
    e.mv(opacity_x(r, percent), y);
    e.up(opacity_x(r, percent), y);
    assert!(with(|s| s.picker && s.slide.is_none()), "soltar deixa o seletor aberto");
}

/// A barra da opacidade: o marca-texto tem a dele (nasce em 50%), as outras ferramentas
/// dividem outra (100%), as marcas já feitas ficam como estavam e o próximo print lembra.
#[test]
fn barra_da_opacidade() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    assert_eq!(with(|s| (s.opacity, s.marker_opacity)), (100, 50), "os padrões da instalação nova");
    let alpha = |e: &Ed| match e.marks().last() {
        Some(an::Mark::Arrow(a)) => an::opacity_of(a.color),
        Some(an::Mark::Rect(f)) => an::opacity_of(f.color),
        Some(an::Mark::Stroke(k)) => an::opacity_of(k.color),
        m => panic!("{m:?}"),
    };

    e.button(ShotButton::Tool(Tool::Marker));
    e.drag((150.0, 150.0), (300.0, 150.0));
    assert_eq!(alpha(&e), 50);
    slide_opacity(&mut e, 85);
    assert_eq!(with(|s| (s.opacity, s.marker_opacity)), (100, 85), "só a do marca-texto");
    // A cor escolhida depois não mexe na opacidade.
    e.button(ShotButton::Color(1));
    e.drag((150.0, 200.0), (300.0, 200.0));
    assert_eq!(alpha(&e), 85);

    e.button(ShotButton::Tool(Tool::Arrow));
    e.drag((150.0, 250.0), (300.0, 250.0));
    assert_eq!(alpha(&e), 100, "a seta continua opaca");
    slide_opacity(&mut e, 40);
    // Fora das pontas, vale o limite; a roda sobre a barra anda de 5 em 5.
    let r = with(|s| s.bar.as_ref().and_then(|b| b.button(ShotButton::Opacity))).unwrap();
    assert_eq!((opacity_at(r, r.x - 50.0), opacity_at(r, r.right() + 50.0)), (an::OPACITY_MIN, an::OPACITY_MAX));
    let (at, width) = (r.center(), with(|s| s.width));
    e.mv(at.x, at.y);
    e.h.ui.wheel(e.form, WheelEvent { position: at, delta: PointF::new(0.0, -2.0 * WHEEL_LINE), lines: true, ..Default::default() });
    assert_eq!(with(|s| (s.opacity, s.width)), (30, width), "a espessura fica");
    e.key(Key::Escape);
    e.button(ShotButton::Tool(Tool::Rect));
    e.drag((150.0, 300.0), (300.0, 400.0));
    assert_eq!(alpha(&e), 30, "as outras ferramentas dividem a mesma");
    assert_eq!(e.marks().len(), 4);

    e.close();
    take_done();
    with(|s| *s = State::default());
    with(reset);
    assert_eq!(with(|s| (s.opacity, s.marker_opacity, s.color)), (30, 85, an::PALETTE[1]), "lidas do config");
}

/// Uma seta translúcida sai na imagem num tom só: o corpo não escurece dentro da ponta.
#[test]
fn seta_translucida_sem_emenda() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    assert_eq!(with(|s| s.tool), Some(Tool::Arrow));
    e.wheel(12); // 16 px: a ponta com 83
    slide_opacity(&mut e, 50);
    e.key(Key::Escape);
    e.drag((200.0, 300.0), (500.0, 300.0));
    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    let bg = px(&d, 200, 100);
    let body = px(&d, 250 - 100, 200);
    assert_ne!(body, bg, "a seta está lá");
    // (417 é a base da ponta; o corpo entrava nela até 434.)
    for x in (210..480).step_by(3) {
        let c = px(&d, x - 100, 200);
        let near = |a: u8, b: u8| a.abs_diff(b) <= 2;
        assert!(near(c.0, body.0) && near(c.1, body.1) && near(c.2, body.2), "x = {x}: {c:?} em vez de {body:?}");
    }
    let full = an::COLOR;
    let half = |bg: u8, shift: u32| (u32::from(bg) + ((full >> shift) & 0xFF)) / 2;
    for (got, want) in [(body.0, half(bg.0, 16)), (body.1, half(bg.1, 8)), (body.2, half(bg.2, 0))] {
        assert!(u32::from(got).abs_diff(want) <= 3, "metade da cor, metade do fundo: {body:?} sobre {bg:?}");
    }
}

/// A opacidade de um texto: digitando, a dele e a dos próximos; com o botão direito num já
/// escrito, só a dele, e o Ctrl+Z volta.
#[test]
fn opacidade_do_texto() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Text));
    e.click(200.0, 200.0);
    e.h.type_text("teste");
    let memo = e.texts()[0].memo;
    slide_opacity(&mut e, 60);
    assert_eq!((an::opacity_of(e.texts()[0].color), with(|s| (s.opacity, s.typing))), (60, (60, Some(memo))));
    let shown = e.h.ui.get_prop(memo, "text_color").expect("a cor do Memo");
    assert!(format!("{shown:?}").contains("153"), "o Memo translúcido: {shown:?}");
    e.key(Key::Escape); // o seletor
    e.key(Key::Enter); // o texto
    e.button(ShotButton::Tool(Tool::Marker));

    let c = memo_rect(&e.h.ui, memo).expect("o texto").center();
    e.h.ui.pointer_down(e.form, Ed::ev(c.x, c.y, PointerButton::Secondary));
    e.h.ui.pointer_up(e.form, Ed::ev(c.x, c.y, PointerButton::Secondary));
    e.h.settle();
    assert_eq!(with(|s| picker_opacity(s)), 60, "a barra mostra a do texto");
    slide_opacity(&mut e, 20);
    e.button(ShotButton::Color(3));
    assert_eq!(e.texts()[0].color, an::with_opacity(an::PALETTE[3], 20), "a cor e a opacidade");
    assert_eq!(with(|s| (s.opacity, s.marker_opacity)), (60, 50), "as das próximas marcas ficam");
    e.ctrl('z');
    assert_eq!(e.texts()[0].color, an::with_opacity(an::COLOR, 60), "um passo do Desfazer");
    e.close();
    take_done();
}

/// O botão direito de novo, com o seletor aberto: ele vai para o novo ponto, também no vão
/// entre ele e a barra; perto da barra, abre para cima do clique, dentro da área.
#[test]
fn botao_direito_leva_o_seletor() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    let mut right = |x: f32, y: f32| {
        e.h.ui.pointer_down(e.form, Ed::ev(x, y, PointerButton::Secondary));
        e.h.ui.pointer_up(e.form, Ed::ev(x, y, PointerButton::Secondary));
        with(|s| s.bar.as_ref().and_then(|b| b.picker)).expect("o seletor aberto")
    };
    let at = |r: RectF| (r.x, r.y);
    assert_eq!(at(right(300.0, 200.0)), (300.0, 200.0));
    assert_eq!(at(right(350.0, 370.0)), (350.0, 370.0), "abaixo dele, no vão até a barra");
    let r = right(540.0, 495.0);
    assert_eq!((r.x, r.bottom()), (540.0, 495.0), "perto da barra: para cima do clique");
    // Em cima dele mesmo, fica onde está.
    assert_eq!(right(r.x + 3.0, r.y + 3.0), r);
    e.close();
    take_done();
}

/// O botão direito num texto (digitando ou já escrito) abre as cores sem apagá-lo nem cobri-lo,
/// e a escolhida vai para ele; o Ctrl+Z volta a cor antes de tirar o texto.
#[test]
fn botao_direito_muda_a_cor_do_texto() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Text));
    e.click(200.0, 200.0);
    e.h.type_text("teste");
    let memo = e.texts()[0].memo;
    let first = e.texts()[0].color;
    let right = |e: &mut Ed| {
        let c = memo_rect(&e.h.ui, memo).expect("o texto").center();
        e.h.ui.pointer_move(e.form, Ed::ev(c.x, c.y, PointerButton::Secondary));
        e.h.ui.pointer_down(e.form, Ed::ev(c.x, c.y, PointerButton::Secondary));
        e.h.ui.pointer_up(e.form, Ed::ev(c.x, c.y, PointerButton::Secondary));
        e.h.settle();
        assert_eq!(e.texts().len(), 1, "o texto continua");
        assert_eq!(memo_text(&e.h.ui, memo), "teste");
        let picker = with(|s| s.bar.as_ref().and_then(|b| b.picker)).expect("as cores abertas");
        assert!(!picker.intersects(memo_rect(&e.h.ui, memo).unwrap()), "sem cobrir o texto");
    };

    // Digitando.
    right(&mut e);
    e.button(ShotButton::Color(3));
    assert_eq!((e.texts()[0].color, with(|s| s.typing)), (an::PALETTE[3], Some(memo)));

    // Já escrito, com outra ferramenta.
    e.key(Key::Enter);
    e.button(ShotButton::Tool(Tool::Pointer));
    right(&mut e);
    e.button(ShotButton::Color(7));
    assert_eq!(e.texts()[0].color, an::PALETTE[7]);

    for color in [an::PALETTE[3], first] {
        e.ctrl('z');
        assert_eq!(e.texts().first().map(|t| t.color), Some(color), "um passo por cor");
    }
    e.ctrl('z');
    assert!(e.texts().is_empty(), "por fim, o texto");
    e.close();
    take_done();
}

/// O print abre sem dona, mesmo com a janela principal aberta (escondida na bandeja): com o
/// `show`, a janela dele era possuída pela principal, e o Windows mostrava a principal (branca,
/// hibernada) depois do print.
#[test]
fn o_print_abre_sem_dona() {
    let _t = crate::testkit::begin();
    take_done();
    with(|s| *s = State::default());
    let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
    crate::generated::register(&mut app.ui);
    let mut h = app.headless();
    let main = crate::generated::FrmMain::create(&mut h.ui).expect("a principal nasce");
    h.ui.show(main).expect("a principal abre");
    with(|s| {
        s.open = true;
        s.on_shot = Some(on_done);
    });
    let rgba: Vec<u8> = (0..W * H).flat_map(|_| [GRAY, GRAY, GRAY, 255]).collect();
    let form = open(&mut h.ui, rgba, W, H, (-1920, 0), 1.0, None).expect("o editor abre");
    assert_eq!(h.ui.form_owner(form), None, "o print não tem dona");
    cancel(&mut h.ui);
    take_done();
}

/// O Esc cancela ao subir, com a descida também no editor: fechando na descida, a subida ia
/// para o app de trás. Um Esc que já estava apertado ao abrir só sobe, e não cancela.
#[test]
fn esc_cancela_ao_soltar() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    let root = e.h.ui.root_of(e.form);
    let esc = KeyEvent { key: Key::Escape, ..Default::default() };
    e.h.ui.key_up(root, esc);
    assert!(with(|s| s.open), "a subida sozinha não cancela");
    e.h.ui.key_down(root, esc);
    assert!(with(|s| s.open), "a descida não fecha");
    e.h.ui.key_up(root, esc);
    let done = take_done();
    assert!(done.len() == 1 && done[0].is_none(), "cancelado ao soltar: {done:?}");
}

/// O − e o + mudam o tamanho como a roda (a espessura; com o Texto, a fonte), e a barra não
/// muda de largura com o número.
#[test]
fn menos_e_mais() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    let bar = || with(|s| s.bar.as_ref().map(|b| b.rect)).expect("barra");
    let before = bar();
    for _ in 0..3 {
        e.button(ShotButton::Bigger);
    }
    e.button(ShotButton::Smaller);
    assert_eq!(with(|s| s.width), an::WIDTH_DEFAULT + 2.0);
    e.button(ShotButton::Tool(Tool::Text));
    e.button(ShotButton::Bigger);
    assert_eq!(with(|s| s.font_size), an::SIZE_DEFAULT + an::SIZE_STEP);
    assert_eq!(bar(), before, "a barra fica do mesmo tamanho");
    e.close();
    take_done();
}

/// O lápis guarda o caminho do mouse; o marca-texto também, largo e translúcido; a linha vai
/// de ponta a ponta sem ponta de seta; o Desfazer tira a última marca.
#[test]
fn lapis_marca_texto_linha_e_desfazer() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Pen));
    e.down(200.0, 200.0);
    for (x, y) in [(210.0, 205.0), (220.0, 215.0), (240.0, 230.0)] {
        e.mv(x, y);
    }
    e.up(240.0, 230.0);
    let pen = |m: &an::Mark| matches!(m, an::Mark::Stroke(k) if !k.marker && k.points == vec![(200.0, 200.0), (210.0, 205.0), (220.0, 215.0), (240.0, 230.0)]);
    assert!(e.marks().last().is_some_and(pen), "{:?}", e.marks());

    e.button(ShotButton::Tool(Tool::Marker));
    e.button(ShotButton::Color(1)); // amarelo
    e.drag((300.0, 300.0), (400.0, 300.0));
    let Some(an::Mark::Stroke(k)) = e.marks().last().cloned() else { panic!("marca-texto: {:?}", e.marks()) };
    assert!(k.marker && k.color == an::with_opacity(an::PALETTE[1], an::OPACITY_MARKER));

    e.button(ShotButton::Tool(Tool::Line));
    e.drag((150.0, 450.0), (650.0, 450.0));
    assert!(matches!(e.marks().last(), Some(an::Mark::Line(a)) if (a.x1, a.x2) == (150.0, 650.0)));

    e.button(ShotButton::Undo);
    assert_eq!(e.marks().len(), 2, "a linha saiu");
    e.ctrl('z');
    assert_eq!(e.marks().len(), 1, "o Ctrl+Z tira o marca-texto");
    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    // O lápis no meio do caminho (220, 215) sai na cor dele (o vermelho).
    let (r, g, b) = px(&d, 220 - 100, 215 - 100);
    assert!(r > 180 && g < 100 && b < 100, "o lápis: {:?}", (r, g, b));
}

/// O marca-texto começa onde o clique foi e termina no mouse: a pintura não passa para trás
/// do clique nem para a frente do fim (a ponta quadrada passava meia largura dos dois lados).
#[test]
fn marca_texto_comeca_no_clique() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Marker));
    e.button(ShotButton::Color(1)); // amarelo
    // Um clique sem arrasto: o marca-texto não tem lado para pintar, não vira marca.
    e.down(500.0, 400.0);
    e.up(500.0, 400.0);
    assert!(e.marks().is_empty(), "{:?}", e.marks());
    e.drag((300.0, 300.0), (400.0, 300.0));
    // Um arrasto curto (antes de o traço escolher a direção): só do clique para o mouse.
    e.down(300.0, 450.0);
    e.mv(304.0, 450.0);
    e.up(304.0, 450.0);
    assert_eq!(e.marks().len(), 2);
    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    let pintado = |x: i32, y: i32| px(&d, x - 100, y - 100) != (GRAY, GRAY, GRAY);
    assert!(pintado(303, 300) && pintado(397, 300), "o traço entre o clique e o fim");
    assert!(!pintado(296, 300), "nada antes do clique");
    assert!(!pintado(404, 300), "nada depois do fim");
    assert!(pintado(302, 450) && !pintado(297, 450), "o curto cresce para o lado do mouse");
    assert!(!pintado(500, 400), "o clique solto não pintou");
}

/// Sem ferramenta (clicar de novo na ativa), arrastar dentro move a área e as marcas ficam
/// onde estavam na tela; a alça do canto puxa os dois lados, com qualquer ferramenta.
#[test]
fn move_e_redimensiona_a_area() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (500.0, 400.0));
    e.drag((150.0, 150.0), (300.0, 200.0)); // uma seta
    e.button(ShotButton::Tool(Tool::Arrow)); // a ativa: solta
    assert_eq!(with(|s| s.tool), None);
    e.drag((300.0, 300.0), (350.0, 250.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(150.0, 50.0, 400.0, 300.0)));
    assert_eq!(e.marks(), vec![arrow(150.0, 150.0, 300.0, 200.0, an::WIDTH_DEFAULT)], "a seta fica no lugar");
    assert!(with(|s| s.editing), "a área continua escolhida");

    // A alça do canto de baixo à direita, com a seta escolhida de novo.
    e.button(ShotButton::Tool(Tool::Arrow));
    e.drag((550.0, 350.0), (600.0, 420.0));
    assert_eq!(with(|s| s.sel), Some(RectF::new(150.0, 50.0, 450.0, 370.0)));
    assert_eq!(e.marks().len(), 1, "puxar a alça não desenha");

    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    assert_eq!(d.area, AreaRect { x: 150 - 1920, y: 50, w: 450, h: 370 });
}

/// A tela do editor como a janela a guarda: cada quadro pinta por cima do anterior só o que
/// foi marcado.
struct Screen {
    image: Vec<u8>,
}

impl Screen {
    fn new(e: &mut Ed) -> Screen {
        let _ = e.h.ui.take_frame(e.form);
        Screen { image: Screen::paint(e, None) }
    }

    fn paint(e: &mut Ed, over: Option<(&[u8], RectF)>) -> Vec<u8> {
        let service = e.h.ui.services_mut().offscreen.take().expect("o desenho fora da tela");
        let (area, form, ui) = (over.map(|o| o.1), e.form, &mut e.h.ui);
        let out = service.render_area_rgba(W as u32, H as u32, Color::BLACK, over, &mut |canvas| ui.paint_region(form, canvas, area));
        e.h.ui.services_mut().offscreen = Some(service);
        out.expect("a pintura por área")
    }

    /// O quadro depois de um movimento do mouse. Devolve quanto da tela ele repintou (de 0 a 1)
    /// e confere que ficou igual à pintura inteira.
    fn mv(&mut self, e: &mut Ed, x: f32, y: f32) -> f32 {
        let ev = e.at(x, y);
        e.h.ui.pointer_move(e.form, ev);
        e.h.ui.process_events();
        let painted = match e.h.ui.take_frame(e.form) {
            aylis::core::FrameDamage::Whole => {
                self.image = Screen::paint(e, None);
                1.0
            }
            aylis::core::FrameDamage::Parts { moves, areas } => {
                assert!(moves.is_empty());
                for &r in &areas {
                    self.image = Screen::paint(e, Some((&self.image, r)));
                }
                areas.iter().map(|r| r.width * r.height).sum::<f32>() / (W * H) as f32
            }
        };
        let full = Screen::paint(e, None);
        let wrong = self.image.chunks_exact(4).zip(full.chunks_exact(4)).position(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) > 48));
        assert_eq!(wrong.map(|i| (i % W as usize, i / W as usize)), None, "sobrou desenho velho com o mouse em {x}, {y}");
        painted
    }
}

/// O editor com cada marca em opaco e translúcido e o seletor de cores aberto, num PNG para
/// olhar (`NOOBS_PRINT_PNG`: o caminho). Rodar com `--ignored`.
#[test]
#[ignore]
fn desenha_o_seletor_num_png() {
    let Ok(path) = std::env::var("NOOBS_PRINT_PNG") else { return };
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((60.0, 60.0), (760.0, 520.0));
    e.wheel(8);
    for (i, percent) in [100, 40].into_iter().enumerate() {
        let x = 90.0 + 330.0 * i as f32;
        for (n, tool) in [Tool::Arrow, Tool::Line, Tool::Rect, Tool::Pen, Tool::Marker].into_iter().enumerate() {
            if with(|s| s.tool) != Some(tool) {
                e.button(ShotButton::Tool(tool));
            }
            slide_opacity(&mut e, percent);
            e.button(ShotButton::Color(n));
            let y = 90.0 + 55.0 * n as f32;
            e.drag((x, y), (x + 280.0, y + 30.0));
        }
        e.button(ShotButton::Tool(Tool::Text));
        slide_opacity(&mut e, percent);
        e.button(ShotButton::Color(3));
        e.click(x, 390.0);
        e.h.type_text("Texto do print");
        e.key(Key::Enter);
    }
    e.button(ShotButton::Tool(Tool::Marker));
    slide_opacity(&mut e, 70);
    let image = Screen::new(&mut e).image;
    std::fs::write(path, crate::win::encode_png_rgba(W as u32, H as u32, &image)).unwrap();
    e.close();
    take_done();
}

/// Selecionar, mover e redimensionar a área repinta só o que muda, e nunca a tela inteira a
/// cada movimento do mouse (a issue 5: no Linux sem placa de vídeo a seleção ficava para trás).
#[test]
fn o_mouse_nao_repinta_a_tela_inteira() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    let mut s = Screen::new(&mut e);
    // Selecionando.
    e.down(100.0, 100.0);
    s.mv(&mut e, 700.0, 500.0);
    for i in 1..=6 {
        let part = s.mv(&mut e, 700.0 + 8.0 * i as f32, 500.0 + 5.0 * i as f32);
        assert!(part < 0.4, "selecionando, repintou {part}");
    }
    e.up(748.0, 530.0);
    // Puxando a alça do canto e movendo, com uma seta na área.
    e.drag((150.0, 150.0), (300.0, 200.0));
    e.down(748.0, 530.0);
    s = Screen::new(&mut e);
    for i in 1..=6 {
        let part = s.mv(&mut e, 748.0 - 8.0 * i as f32, 530.0 - 5.0 * i as f32);
        assert!(part < 0.6, "redimensionando, repintou {part}");
    }
    e.up(700.0, 500.0);
    // Com um texto: a camada dele também se repinta, e nada fica para trás.
    e.button(ShotButton::Tool(Tool::Text));
    e.click(400.0, 300.0);
    e.h.type_text("teste");
    e.key(Key::Enter);
    let c = memo_rect(&e.h.ui, e.texts()[0].memo).unwrap().center();
    e.down(c.x, c.y);
    s = Screen::new(&mut e);
    for i in 1..=6 {
        let part = s.mv(&mut e, c.x + 9.0 * i as f32, c.y + 6.0 * i as f32);
        assert!(part < 0.3, "levando o texto, repintou {part}");
    }
    e.up(c.x + 54.0, c.y + 36.0);
    e.button(ShotButton::Tool(Tool::Text)); // a ativa: solta
    e.down(300.0, 400.0);
    s = Screen::new(&mut e);
    for i in 1..=6 {
        let part = s.mv(&mut e, 300.0 + 7.0 * i as f32, 400.0 + 4.0 * i as f32);
        assert!(part < 1.0, "movendo a área com texto, repintou {part}");
    }
    e.up(342.0, 424.0);
    e.close();
    take_done();
}

/// Retângulo: arrastar dentro da área demarca de canto a canto, na cor e na espessura
/// escolhidas; um risco sem altura não vira retângulo.
#[test]
fn retangulo_demarca_area() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Rect));
    e.button(ShotButton::Color(2));
    // Arrastado de baixo-direita para cima-esquerda, com a roda +2 no meio.
    e.down(400.0, 350.0);
    e.mv(300.0, 250.0);
    e.wheel(2);
    e.mv(200.0, 150.0);
    e.up(200.0, 150.0);
    e.drag((150.0, 300.0), (450.0, 301.0)); // sem altura: nada
    let w = an::WIDTH_DEFAULT + 2.0;
    assert_eq!(e.marks(), vec![an::Mark::Rect(an::Frame { x1: 400.0, y1: 350.0, x2: 200.0, y2: 150.0, width: w, color: an::PALETTE[2] })]);
    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    let green = |p: (u8, u8, u8)| p.1 > 120 && p.0 < 120 && p.2 < 120;
    assert!(green(px(&d, 200 - 100, 250 - 100)), "a borda esquerda: {:?}", px(&d, 100, 150));
    assert_eq!(px(&d, 300 - 100, 250 - 100), (GRAY, GRAY, GRAY), "o miolo fica como estava");
}

/// O texto é um Memo do Aylis: nasce no clique (a linha centrada nele), normal e com 20 px,
/// recebe o que se digita, a cor da barra e a roda (o tamanho); Ctrl+B, Ctrl+I e Ctrl+S
/// trocam o estilo; Enter termina (sem salvar); um texto deixado vazio some; e o texto sai
/// na imagem final.
#[test]
fn texto_no_memo() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Text));
    e.click(200.0, 200.0);
    let t = e.texts().pop().expect("o texto nasceu");
    assert_eq!(with(|s| s.typing), Some(t.memo), "digitando no texto novo");
    assert_eq!((t.size, t.style), (an::SIZE_DEFAULT, 0), "20 px, sem negrito");
    assert_eq!(e.h.ui.focused(e.form), Some(t.memo), "o Memo com o foco");
    e.h.type_text("Olá");
    assert_eq!(memo_text(&e.h.ui, t.memo), "Olá");
    e.button(ShotButton::Color(3)); // azul, no texto sendo digitado
    e.wheel(4); // +8 px
    e.ctrl('b');
    let t2 = e.texts()[0];
    assert_eq!((t2.color, t2.size, t2.style), (an::PALETTE[3], an::SIZE_DEFAULT + 8.0, an::STYLE_BOLD));
    assert_eq!(e.h.ui.get_prop(t.memo, "font_weight").ok(), Some(PropValue::Enum("bold".into())));
    assert_eq!(with(|s| s.typing), Some(t.memo), "a cor, a roda e o estilo não terminam o texto");
    e.key(Key::Enter);
    assert_eq!(with(|s| s.typing), None, "Enter termina o texto");
    assert!(take_done().is_empty(), "Enter digitando não salva");
    assert_eq!(memo_text(&e.h.ui, t.memo), "Olá", "o Enter não virou linha nova");

    // Um texto começado e deixado vazio some.
    e.click(500.0, 450.0);
    assert_eq!(e.texts().len(), 2);
    e.button(ShotButton::Tool(Tool::Arrow));
    assert_eq!(e.texts().len(), 1, "o texto vazio saiu");

    e.button(ShotButton::Save);
    let d = take_done().pop().flatten().expect("salvo");
    // Algum pixel azul em volta do texto (o canto dele em 200, 200 − meia linha).
    let blue = (90..130).flat_map(|y| (95..200).map(move |x| (x, y))).filter(|&(x, y)| {
        let (r, g, b) = px(&d, x, y);
        b > 160 && r < 100 && g < 160
    });
    assert!(blue.count() > 20, "o texto azul na imagem final");
}

/// Digitando, o Ctrl+C copia o print, com o texto nele; com um trecho do texto selecionado, só o
/// trecho, e o editor continua aberto. Vale no print novo e na edição de um salvo.
#[test]
fn ctrl_c_no_texto_copia_o_print() {
    let _t = crate::testkit::begin();
    for saved in [false, true] {
        let mut e = if saved { Ed::edit([0, 0, 0, 255].repeat(600 * 400), 600, 400) } else { Ed::open() };
        if !saved {
            e.drag((100.0, 100.0), (700.0, 500.0));
        }
        let sel = with(|s| s.sel).expect("a área");
        // A ferramenta fica lembrada: na segunda volta já é a de texto, e o clique a soltaria.
        if with(|s| s.tool) != Some(Tool::Text) {
            e.button(ShotButton::Tool(Tool::Text));
        }
        e.click(sel.x + 200.0, sel.y + 200.0);
        let memo = with(|s| s.typing).expect("digitando");
        e.button(ShotButton::Color(3)); // azul
        e.h.type_text("teste");

        e.ctrl('a');
        e.ctrl('c');
        e.h.settle();
        assert!(take_done().is_empty(), "com o texto selecionado, o print não sai (salvo: {saved})");
        assert_eq!(with(|s| s.typing), Some(memo), "continua digitando");

        e.key(Key::End);
        e.ctrl('c');
        e.h.settle();
        let d = take_done().pop().flatten().expect("copiado");
        assert_eq!(d.action, ShotAction::Copy, "salvo: {saved}");
        let blue = (0..d.area.h).flat_map(|y| (0..d.area.w).map(move |x| (x, y))).filter(|&(x, y)| {
            let (r, g, b) = px(&d, x, y);
            b > 160 && r < 100 && g < 160
        });
        assert!(blue.count() > 20, "o texto está na imagem copiada (salvo: {saved})");
    }
}

/// Um texto já escrito anda com o arrasto (com qualquer ferramenta) e não sai da área; o clique
/// nele volta a editar; digitando, a moldura o leva e a digitação continua. O Ctrl+Z traz de
/// volta antes de tirar o texto.
#[test]
fn move_o_texto() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 500.0));
    e.button(ShotButton::Tool(Tool::Text));
    e.click(200.0, 200.0);
    e.h.type_text("teste");
    e.key(Key::Enter);
    let memo = e.texts()[0].memo;
    // Arredondado: as contas da camada deixam uma sobra na última casa.
    let rect = |e: &Ed| {
        let r = memo_rect(&e.h.ui, memo).unwrap();
        let cut = |v: f32| (v * 100.0).round() / 100.0;
        RectF::new(cut(r.x), cut(r.y), cut(r.width), cut(r.height))
    };
    let near = |a: (f32, f32), b: (f32, f32)| assert!((a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05, "{a:?} e {b:?}");
    let r0 = rect(&e);
    let c = r0.center();

    // Arrastar com a ferramenta de texto: move, sem criar outro texto nem editar.
    e.drag((c.x, c.y), (c.x + 120.0, c.y + 80.0));
    let r1 = rect(&e);
    near((r1.x - r0.x, r1.y - r0.y), (120.0, 80.0));
    assert_eq!((e.texts().len(), with(|s| s.typing)), (1, None));

    // Com a seta também: não desenha por cima.
    e.button(ShotButton::Tool(Tool::Arrow));
    let c = r1.center();
    e.drag((c.x, c.y), (c.x - 20.0, c.y));
    assert!(e.marks().is_empty());
    near((rect(&e).x, rect(&e).y), (r1.x - 20.0, r1.y));

    // Para fora da área: o ponto pego para na borda.
    let c = rect(&e).center();
    e.drag((c.x, c.y), (1100.0, 300.0));
    assert!((rect(&e).center().x - 700.0).abs() < 1.0);

    // Cada Ctrl+Z desfaz um passo; o texto só sai no último.
    e.ctrl('z');
    near((rect(&e).x, rect(&e).y), (r1.x - 20.0, r1.y));
    e.ctrl('z');
    e.ctrl('z');
    near((rect(&e).x, rect(&e).y), (r0.x, r0.y));

    // O clique volta a editar, com o cursor no fim.
    let c = r0.center();
    e.click(c.x, c.y);
    assert_eq!(with(|s| s.typing), Some(memo));
    e.h.type_text("2");
    assert_eq!(memo_text(&e.h.ui, memo), "teste2");

    // Digitando, a moldura em volta leva o texto e ele continua em edição.
    let (r, b) = (rect(&e), with(|s| s.text_box).expect("a moldura"));
    e.drag((b.x + 2.0, r.center().y), (b.x + 42.0, r.center().y + 30.0));
    let r2 = rect(&e);
    near((r2.x - r.x, r2.y - r.y), (40.0, 30.0));
    assert_eq!((with(|s| s.typing), e.texts().len()), (Some(memo), 1));
    e.key(Key::Enter);
    assert_eq!(with(|s| s.text_box), None, "terminado, sem moldura");

    e.ctrl('z');
    e.ctrl('z');
    assert!(e.texts().is_empty() && !e.h.ui.contains(memo));
    e.close();
    take_done();
}

/// O alfinete e o Ctrl+P entregam a imagem para fixar na tela.
#[test]
fn fixa_o_print() {
    let _t = crate::testkit::begin();
    for by_key in [false, true] {
        let mut e = Ed::open();
        e.drag((100.0, 100.0), (700.0, 500.0));
        if by_key {
            e.ctrl('p');
        } else {
            e.button(ShotButton::Pin);
        }
        let d = take_done().pop().flatten().expect("fixado");
        assert_eq!((d.action, d.area), (ShotAction::Pin, AreaRect { x: -1820, y: 100, w: 600, h: 400 }));
    }
}

/// A ferramenta, a cor e os tamanhos ficam para o próximo print (e no config); as marcas, não.
#[test]
fn lembra_ferramenta_e_cor() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    assert_eq!(with(|s| (s.tool, s.color, s.width, s.font_size)), (Some(Tool::Arrow), an::COLOR, 4.0, an::SIZE_DEFAULT), "os padrões da instalação nova");
    e.drag((100.0, 100.0), (500.0, 400.0));
    e.button(ShotButton::Tool(Tool::Text));
    e.button(ShotButton::Color(1));
    e.wheel(-2);
    e.close();
    take_done();
    // A memória zerada (fechar o NoOBS) lê de volta do config.
    with(|s| *s = State::default());
    with(reset);
    assert_eq!(with(|s| (s.tool, s.color, s.font_size, s.width, s.items.len())), (Some(Tool::Text), an::PALETTE[1], an::SIZE_DEFAULT - 4.0, an::WIDTH_DEFAULT, 0));
}

/// A ferramenta do atalho: o editor abre com ela (ou sem nenhuma) e, sem trocar, a última
/// usada continua a do config; trocando, a nova vira a última usada.
#[test]
fn abre_com_a_ferramenta_do_atalho() {
    let _t = crate::testkit::begin();
    config::set_config_str("shotTool", "rect");
    assert_eq!(start_tool_of("marker"), Some(Some(Tool::Marker)));
    assert_eq!(start_tool_of("none"), Some(None));
    assert_eq!(start_tool_of(""), None);
    assert_eq!(start_tool_of("laser"), None, "desconhecida: a última usada");

    let open_with = |key: &str| {
        let tool = start_tool_of(key);
        with(|s| {
            *s = State::default();
            s.start_tool = tool;
            reset(s);
            s.tool
        })
    };
    assert_eq!(open_with("pen"), Some(Tool::Pen));
    with(|s| save_prefs(s));
    assert_eq!(config::get_config_str("shotTool", ""), "rect", "sem trocar, a última usada fica");
    assert_eq!(open_with("none"), None, "nenhuma: só mover a área");
    assert_eq!(open_with(""), Some(Tool::Rect), "a última usada");

    open_with("pen");
    with(|s| {
        s.tool = Some(Tool::Text);
        save_prefs(s);
    });
    assert_eq!(config::get_config_str("shotTool", ""), "text", "trocou: vira a última usada");
}

/// Mover: a área inteira anda e não sai do form. Alça: os lados puxados andam, sem passar do
/// oposto (fica com o mínimo) nem sair do form.
#[test]
fn mover_e_puxar_a_area() {
    let r = RectF::new(100.0, 100.0, 300.0, 200.0);
    assert_eq!(adjusted(r, Grab::Move, 50.0, -20.0, 1000.0, 800.0), RectF::new(150.0, 80.0, 300.0, 200.0));
    assert_eq!(adjusted(r, Grab::Move, 900.0, -500.0, 1000.0, 800.0), RectF::new(700.0, 0.0, 300.0, 200.0));
    let corner = Grab::Edges { left: false, top: false, right: true, bottom: true };
    assert_eq!(adjusted(r, corner, 30.0, 40.0, 1000.0, 800.0), RectF::new(100.0, 100.0, 330.0, 240.0));
    let left = Grab::Edges { left: true, top: false, right: false, bottom: false };
    assert_eq!(adjusted(r, left, 1000.0, 0.0, 1000.0, 800.0).x, 400.0 - MIN_SIZE, "não passa do lado oposto");
    assert_eq!(adjusted(r, left, -500.0, 0.0, 1000.0, 800.0).x, 0.0, "nem sai do form");
    assert_eq!(handles(r).count(), 8);
    assert_eq!(handle_at(r, PointF::new(402.0, 298.0), 1.0), Some(corner));
    assert_eq!(handle_at(r, PointF::new(250.0, 200.0), 1.0), None, "o meio da área não é alça");
}

/// "Abrir com a última área": o editor já nasce com ela escolhida (a barra e as alças à
/// vista), e salvar direto entrega a mesma área; uma área que não cabe mais na tela é
/// ignorada (abre como sempre).
#[test]
fn abre_com_a_ultima_area() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open_at(Some(AreaRect { x: -1920 + 200, y: 150, w: 320, h: 240 }));
    assert!(with(|s| s.editing));
    assert_eq!(with(|s| s.sel), Some(RectF::new(200.0, 150.0, 320.0, 240.0)));
    assert!(with(|s| s.bar.is_some()), "a barra aparece");
    e.key(Key::Enter);
    let d = take_done().pop().flatten().expect("salvo");
    assert_eq!(d.area, AreaRect { x: -1920 + 200, y: 150, w: 320, h: 240 });

    let _e = Ed::open_at(Some(AreaRect { x: -1920 + 1100, y: 150, w: 320, h: 240 }));
    assert!(with(|s| !s.editing && s.sel.is_none()), "fora do form: a seleção começa vazia");
}

/// Um print salvo, maior que o monitor: aparece reduzido, com a imagem toda escolhida; a área
/// não sai dela e o resultado sai no tamanho real, pixel por pixel.
#[test]
fn edita_um_print_salvo() {
    let _t = crate::testkit::begin();
    let (w, h) = (1701, 1133);
    let pixel = |x: i32, y: i32| ((x * 7 % 256) as u8, (y * 5 % 256) as u8, ((x / 64 + y / 64) % 2 * 255) as u8);
    let open = || {
        let rgba: Vec<u8> = (0..h).flat_map(|y| (0..w).flat_map(move |x| { let p = pixel(x, y); [p.0, p.1, p.2, 255] })).collect();
        Ed::edit(rgba, w, h)
    };
    let check = |d: &ShotDone| {
        assert_eq!(d.rgba.len(), (d.area.w * d.area.h * 4) as usize);
        for (x, y) in [(0, 0), (d.area.w / 3, d.area.h / 2), (d.area.w - 1, d.area.h - 1)] {
            let (got, want) = (px(d, x, y), pixel(d.area.x + x, d.area.y + y));
            let near = |a: u8, b: u8| a.abs_diff(b) <= 6;
            assert!(near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2), "({x}, {y}): {got:?}, era {want:?}");
        }
    };

    // Salvar direto: a imagem inteira.
    let mut e = open();
    assert!(with(|s| s.bar.is_some() && s.editing), "já com a barra");
    e.key(Key::Enter);
    let d = take_done().pop().flatten().expect("salvo");
    assert_eq!((d.action, d.area), (ShotAction::Save, AreaRect { x: 0, y: 0, w, h }));
    check(&d);

    // Puxar a alça do canto para fora não sai da imagem; para dentro, recorta.
    let mut e = open();
    let r = with(|s| s.edit).unwrap().rect;
    e.drag((r.x, r.y), (r.x - 300.0, r.y - 300.0));
    assert_eq!(with(|s| s.sel.map(|s| (s.x, s.y))), Some((r.x, r.y)));
    e.drag((r.x, r.y), (r.x + 200.0, r.y + 100.0));
    e.h.press_with(KeyEvent { key: Key::Enter, modifiers: Modifiers { shift: true, ..Default::default() }, ..Default::default() });
    let d = take_done().pop().flatten().expect("salvo");
    assert_eq!(d.action, ShotAction::SaveOpen);
    assert_eq!((d.area.x + d.area.w, d.area.y + d.area.h), (w, h), "o canto oposto fica");
    assert!(d.area.x > 200 && d.area.y > 100, "em pixels da imagem: {:?}", d.area);
    check(&d);

    // Um print que cabe fica no tamanho real, no meio.
    assert_eq!(Edit::fit(100, 50, RectF::new(1000.0, 0.0, 500.0, 400.0), 1.0), Edit { w: 100, h: 50, rect: RectF::new(1200.0, 175.0, 100.0, 50.0), scale: 1.0 });
}

/// A edição fica dentro da janela: ao mudar o tamanho dela, a imagem, a área, as marcas e os
/// textos acompanham; digitando, o Enter só termina o texto; o botão direito não cancela, e o
/// Esc fecha e tira o editor da janela.
#[test]
fn a_edicao_acompanha_a_janela() {
    let _t = crate::testkit::begin();
    let (w, h) = (2000, 1000);
    let mut e = Ed::edit([GRAY, GRAY, GRAY, 255].repeat((w * h) as usize), w, h);
    let child = with(|s| s.form).unwrap();
    assert_eq!(e.h.ui.parent(child), Some(e.form), "dentro da janela");
    assert!(!is_active(), "o print da tela continua livre");

    // Uma seta e um texto, em pixels da imagem.
    let image = |x: f32, y: f32| with(|s| s.edit).map(|e| ((x - e.rect.x) / e.scale, (y - e.rect.y) / e.scale)).unwrap();
    e.button(ShotButton::Tool(Tool::Line));
    e.drag((300.0, 300.0), (600.0, 400.0));
    let line = |e: &Ed| match e.marks()[0] {
        an::Mark::Line(a) => (image(a.x1, a.y1), image(a.x2, a.y2), a.width / with(|s| s.edit).unwrap().scale),
        _ => panic!("uma linha"),
    };
    e.button(ShotButton::Tool(Tool::Text));
    e.click(700.0, 300.0);
    e.h.type_text("oi");
    e.key(Key::Enter);
    assert!(with(|s| s.open && s.typing.is_none()), "o Enter terminou o texto, não a edição");
    assert_eq!(e.texts().len(), 1);
    let text = |e: &Ed| {
        let (t, at) = (e.texts()[0], with(|s| s.texts_at));
        let c = e.h.ui.control(t.memo).unwrap();
        (image(c.left() + at.0, c.top() + at.1), t.size / with(|s| s.edit).unwrap().scale)
    };
    let (l0, t0) = (line(&e), text(&e));

    e.h.ui.control_mut(e.form).unwrap().set_size(700.0, 600.0);
    e.h.settle();
    let edit = with(|s| s.edit).unwrap();
    assert!(edit.rect.right() <= 700.0 && edit.rect.bottom() <= 600.0, "cabe na janela menor: {edit:?}");
    assert_eq!(edit.pixels(with(|s| s.sel).unwrap()), AreaRect { x: 0, y: 0, w, h });
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1.0, "{a} e {b}");
    let (l1, t1) = (line(&e), text(&e));
    for (a, b) in [(l0.0 .0, l1.0 .0), (l0.0 .1, l1.0 .1), (l0.1 .0, l1.1 .0), (l0.1 .1, l1.1 .1), (l0.2, l1.2), (t0.0 .0, t1.0 .0), (t0.0 .1, t1.0 .1), (t0.1, t1.1)] {
        near(a, b);
    }

    e.h.ui.pointer_up(e.form, Ed::ev(300.0, 300.0, PointerButton::Secondary));
    e.h.settle();
    assert!(is_editing() && take_done().is_empty() && with(|s| s.picker), "o botão direito abre o seletor, sem cancelar");
    e.key(Key::Escape);
    assert!(is_editing() && with(|s| !s.picker), "o Esc fecha o seletor");
    e.key(Key::Escape);
    assert!(is_editing() && with(|s| s.tool.is_none()), "o Esc solta a ferramenta");
    e.key(Key::Escape);
    assert!(!is_editing() && !e.h.ui.contains(child), "fechou e saiu da janela");
    assert!(matches!(take_done()[..], [None]), "cancelado");
}

/// O Ponteiro: a prévia segue o mouse na área (e o cursor some), a roda muda o tamanho, o
/// Shift+roda gira de 15 em 15°, o seletor troca o ponteiro e o clique o põe com o ponto quente
/// no clique. Vai para a imagem (branco e preto sobre o cinza), o Ctrl+Z tira, e a escolha
/// fica no config.
#[test]
fn ponteiro_do_mouse() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (500.0, 400.0));
    e.button(ShotButton::Tool(Tool::Pointer));
    let bar = with(|s| s.bar.clone()).unwrap();
    assert!(bar.button(ShotButton::PointerMenu).is_some() && bar.button(ShotButton::ColorMenu).is_none(), "sem cor: qual ponteiro");
    assert_eq!(with(|s| (s.pointer_kind, s.pointer_size, s.pointer_angle, s.pointer_own)), (CursorKind::Arrow, pt::SIZE_DEFAULT, 0.0, true), "com os cursores do usuário");
    // O desenho padrão (os pixels conferidos embaixo são os dele).
    e.button(ShotButton::PointerMenu);
    e.button(ShotButton::PointerOwn);
    assert_eq!(with(|s| (s.pointer_own, s.picker)), (false, true), "troca e o seletor fica aberto");
    e.button(ShotButton::PointerMenu);

    // A prévia no mouse, dentro da área; fora, some.
    e.mv(200.0, 200.0);
    assert_eq!(with(|s| s.pointer_at), Some(PointF::new(200.0, 200.0)));
    assert_eq!(with(|s| s.cursor), "none", "a prévia é o cursor");
    e.mv(700.0, 600.0);
    assert!(with(|s| preview(s)).is_none());

    // A roda: o tamanho; o Shift+roda: o giro (para baixo, no sentido horário).
    e.wheel(2);
    assert_eq!(with(|s| s.pointer_size), pt::SIZE_DEFAULT + 2.0 * pt::SIZE_STEP);
    let at = PointF::new(300.0, 250.0);
    let shift = Modifiers { shift: true, ..Default::default() };
    e.h.ui.wheel(e.form, WheelEvent { position: at, delta: PointF::new(0.0, -3.0 * WHEEL_LINE), modifiers: shift, lines: true, ..Default::default() });
    e.h.settle();
    assert_eq!(with(|s| (s.pointer_angle, s.pointer_size)), (45.0, 40.0), "o Shift+roda gira e não muda o tamanho");
    e.h.ui.wheel(e.form, WheelEvent { position: at, delta: PointF::new(WHEEL_LINE, 0.0), modifiers: shift, lines: true, ..Default::default() });
    e.h.settle();
    assert_eq!(with(|s| s.pointer_angle), 30.0, "a roda lateral também gira");

    // O seletor: a mão.
    e.button(ShotButton::PointerMenu);
    assert!(with(|s| s.picker));
    e.button(ShotButton::PointerKind(1));
    assert_eq!(with(|s| (s.pointer_kind, s.picker)), (CursorKind::Hand, false));

    e.click(300.0, 250.0);
    assert_eq!(e.marks(), vec![an::Mark::Pointer(pt::Pointer { x: 300.0, y: 250.0, kind: CursorKind::Hand, size: 40.0, angle: 30.0, own: false })]);
    e.ctrl('z');
    assert!(e.marks().is_empty(), "o Ctrl+Z tira");

    // Sem girar, a seta: na imagem, o contorno preto e o miolo branco logo abaixo da ponta.
    e.button(ShotButton::PointerMenu);
    e.button(ShotButton::PointerKind(0));
    e.wheel(-2);
    for _ in 0..2 {
        e.h.ui.wheel(e.form, WheelEvent { position: at, delta: PointF::new(0.0, WHEEL_LINE), modifiers: shift, lines: true, ..Default::default() });
    }
    e.h.settle();
    assert_eq!(with(|s| (s.pointer_angle, s.pointer_size)), (0.0, 32.0));
    e.click(200.0, 200.0);
    e.key(Key::Enter);
    let done = take_done();
    let Some(Some(d)) = done.first() else { panic!("salvo: {done:?}") };
    // (200, 200) do form é (100, 100) da imagem. Dentro da seta (x 1..11, y 3..15), branco;
    // à esquerda da ponta, o cinza do print.
    assert_eq!(px(d, 103, 110), (255, 255, 255), "o miolo branco");
    assert_eq!(px(d, 95, 110), (GRAY, GRAY, GRAY), "fora da seta");
    let edge = px(d, 99, 110);
    assert!(edge.0 < 60, "o contorno preto: {edge:?}");

    // A escolha fica no config.
    with(|s| *s = State::default());
    with(reset);
    assert_eq!(with(|s| (s.tool, s.pointer_kind, s.pointer_size, s.pointer_angle, s.pointer_own)), (Some(Tool::Pointer), CursorKind::Arrow, 32.0, 0.0, false));
}

/// O texto do print (o OCR): enquanto lê, o Ctrl+Shift+C só avisa; lido, copia o da área e
/// fecha o editor (sem botão na barra). A ferramenta de texto seleciona arrastando, o Ctrl+C copia a seleção (sem
/// fechar) e o Ctrl+A seleciona tudo da área; a seleção não vai para a imagem.
#[test]
fn copia_o_texto_do_print() {
    let _t = crate::testkit::begin();
    let mut e = Ed::open();
    assert_eq!(with(|s| s.ocr.clone()), Ocr::Reading, "lê ao abrir");
    e.drag((100.0, 100.0), (700.0, 400.0));
    e.ctrl_shift('C');
    assert!(with(|s| s.notice.is_some()), "ainda lendo: avisa");
    assert!(take_done().is_empty(), "o editor continua aberto");

    let w = |text: &str, x: f32, y: f32, line: usize| crate::ocr::Word { text: text.into(), x, y, w: 60.0, h: 20.0, line };
    let words = vec![
        w("fora", 10.0, 10.0, 0),
        w("Primeira", 120.0, 150.0, 1),
        w("linha", 200.0, 150.0, 1),
        w("segunda", 120.0, 200.0, 2),
        w("linha", 200.0, 200.0, 2),
        w("terceira", 120.0, 250.0, 3),
    ];
    set_words(&mut e.h.ui, words.clone());
    e.h.settle();
    e.ctrl_shift('C');
    assert_eq!(aylis::core::clipboard::text(&mut e.h.ui).as_deref(), Some("Primeira linha\nsegunda linha\nterceira"), "a palavra fora da área não entra");
    assert!(matches!(take_done().as_slice(), [None]), "o texto todo copiado fecha o editor");
    assert!(!with(|s| s.open));

    // A ferramenta de texto: arrastar de "linha" (1ª) até "segunda".
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 400.0));
    set_words(&mut e.h.ui, words);
    e.h.settle();
    e.button(ShotButton::Tool(Tool::Ocr));
    e.drag((225.0, 160.0), (140.0, 205.0));
    assert_eq!(with(|s| s.text_sel), Some((2, 3)));
    e.ctrl('c');
    assert_eq!(aylis::core::clipboard::text(&mut e.h.ui).as_deref(), Some("linha\nsegunda"));
    assert!(take_done().is_empty(), "o Ctrl+C com texto selecionado não fecha");

    e.ctrl('a');
    assert_eq!(with(|s| s.text_sel), Some((1, 5)));

    // Outra ferramenta: a seleção some; o Ctrl+C volta a copiar a imagem.
    e.button(ShotButton::Tool(Tool::Arrow));
    assert_eq!(with(|s| s.text_sel), None);
    e.ctrl('c');
    let d = take_done().pop().flatten().expect("a imagem copiada");
    assert_eq!(d.action, ShotAction::Copy);
    assert_eq!(px(&d, 150, 70), (GRAY, GRAY, GRAY), "nada do texto no print");

    // O OCR de verdade: um texto escrito no print, na imagem que sai, volta como texto (sem
    // idioma de reconhecimento no Windows, o motivo).
    let mut e = Ed::open();
    e.drag((50.0, 50.0), (1150.0, 400.0));
    e.button(ShotButton::Tool(Tool::Text));
    // Preto: o OCR vê em tons de cinza, e o vermelho some no cinza do print de teste.
    e.button(ShotButton::Color(5));
    e.click(100.0, 150.0);
    for _ in 0..10 {
        e.wheel(4);
    }
    e.h.type_text("NoOBS copia texto");
    e.key(Key::Enter);
    e.button(ShotButton::Copy);
    let d = take_done().pop().flatten().expect("a imagem com o texto");
    match crate::ocr::recognize(&d.rgba, d.area.w as u32, d.area.h as u32) {
        Ok((words, lang)) => {
            let text = crate::ocr::text_of(&words);
            assert!(text.to_lowercase().contains("copia texto"), "o OCR ({lang}) leu {text:?}");
        }
        Err(why) => eprintln!("sem OCR neste Windows: {why}"),
    }

    // Sem OCR no Windows: o motivo na dica.
    let mut e = Ed::open();
    e.drag((100.0, 100.0), (700.0, 400.0));
    with(|s| s.ocr = Ocr::Failed("nenhum idioma".into()));
    e.ctrl_shift('C');
    assert!(with(|s| s.notice.as_ref().is_some_and(|(n, _)| n.contains("nenhum idioma"))));
}
