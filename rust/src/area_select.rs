//! Seleção de ÁREA da tela ("Capturar... → Área" e a área de um atalho).
//!
//! Escurece TODOS os monitores com o form `frmAreaSelect` (transparente, em tela cheia e com
//! `span_monitors`: uma janela por monitor, cada uma na placa do seu), e o usuário arrasta o
//! retângulo que quer gravar, que fica sem o escuro: dentro dele a tela aparece nítida e
//! andando. Soltar o botão confirma; Esc ou o botão direito cancelam. (O print tem o editor
//! dele, sobre a tela congelada: [`crate::print_editor`].)
//!
//! Coordenadas: pixels FÍSICOS (o form é `physical_pixels`), na área de trabalho virtual
//! (origem no monitor principal, pode ser negativa).
//!
//! Main thread. Quem chama não tem o `Ui`: o form nasce na fila da tela.

use std::cell::RefCell;

use aylis::prelude::*;

use crate::engine::AreaRect;
use crate::generated::FrmAreaSelect;
use crate::print_editor::{label, round_box, selection_edges, sx, text_style};
use crate::{lang, log, mainthread};

/// Opacidade do escuro (0..255).
const DIM_ALPHA: u8 = 150;
/// Menor área aceita, em px físicos: arrastar menos que isso é clique perdido.
pub const MIN_SIZE: i32 = 32;
/// Quanto esperar a janela sair da tela antes de avisar quem abriu (a gravação começa ali, e o
/// escuro não pode entrar no primeiro quadro).
const GONE_MS: u64 = 30;

pub type OnSelected = fn(Option<AreaRect>);

#[derive(Default)]
struct State {
    open: bool,
    form: Option<ComponentId>,
    stage: Option<ComponentId>,
    /// Canto superior esquerdo da área de trabalho virtual (form → tela).
    origin: (i32, i32),
    /// A escala do sistema.
    k: f32,
    /// Onde o arrasto começou.
    anchor: Option<PointF>,
    /// Seleção atual, normalizada.
    sel: Option<RectF>,
    /// Onde vai a instrução antes do 1º clique: o monitor do cursor.
    hint_rect: RectF,
    hint_visible: bool,
    /// Chave do texto de instrução (gravar agora ou só salvar a área).
    hint_key: &'static str,
    /// O Esc desceu aqui: cancela ao subir (a subida não vai para o programa de trás).
    esc: bool,
    on_selected: Option<OnSelected>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Seleção aberta agora (a de área ou o editor do print)?
pub fn is_active() -> bool {
    #[cfg(test)]
    if TEST_PENDING.with(|p| p.get().is_some()) {
        return true;
    }
    with(|s| s.open) || crate::print_editor::is_active()
}

// Teste: a seleção de verdade escurece todos os monitores e espera o mouse.
// Aqui ela só fica "aberta" até o teste dizer o que o usuário escolheu.
#[cfg(test)]
thread_local! {
    static TEST_PENDING: std::cell::Cell<Option<OnSelected>> = const { std::cell::Cell::new(None) };
}

/// Teste: termina a seleção aberta como se o usuário tivesse arrastado
/// (`Some`) ou apertado Esc (`None`). `false` se não havia seleção aberta.
#[cfg(test)]
pub fn test_finish(result: Option<AreaRect>) -> bool {
    match TEST_PENDING.with(|p| p.take()) {
        Some(cb) => {
            cb(result);
            true
        }
        None => false,
    }
}

/// Abre a seleção. `false` se já há uma aberta ou o sistema não grava uma área.
pub fn start(on_selected: OnSelected) -> bool {
    start_with_hint(on_selected, "Arraste para escolher a área que será gravada  •  Esc cancela")
}

/// Como [`start`], com outra instrução na tela (ex.: definir a área salva).
pub fn start_with_hint(on_selected: OnSelected, hint_key: &'static str) -> bool {
    if is_active() {
        return false;
    }
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("area_select:{hint_key}"));
        TEST_PENDING.with(|p| p.set(Some(on_selected)));
        return true;
    }
    #[allow(unreachable_code)]
    {
        if !cfg!(windows) {
            log::log("AreaSelect: o motor desta plataforma ainda nao grava uma area.");
            return false;
        }
        begin(crate::screenshot::virtual_screen(), on_selected, hint_key);
        crate::app_view::with_ui(|ui| {
            if let Err(e) = open(ui, crate::screenshot::virtual_screen()) {
                log!("AreaSelect: o form nao abriu ({e}).");
                finish(ui, None);
            }
        });
        true
    }
}

fn begin(screen: AreaRect, on_selected: OnSelected, hint_key: &'static str) {
    with(|s| *s = State { open: true, origin: (screen.x, screen.y), k: 1.0, hint_visible: true, hint_key, on_selected: Some(on_selected), ..Default::default() });
}

fn open(ui: &mut Ui, screen: AreaRect) -> Result<(), String> {
    let form = FrmAreaSelect::create(ui).map_err(|e| e.to_string())?;
    let f = FrmAreaSelect::components_of(ui, form).ok_or("os componentes do frmAreaSelect")?;
    let stage = f.pnlAreaSelect.id;
    if let Some(cb) = ui.control_mut(form) {
        cb.set_size(screen.w as f32, screen.h as f32);
    }
    // Instrução no monitor onde o cursor está (é pra onde o usuário olha).
    let index = ui.cursor_position().and_then(|c| c.monitor).unwrap_or(0);
    let hint = ui.monitors().get(index).map_or(RectF::new(0.0, 0.0, screen.w as f32, screen.h as f32), |m| RectF::new((m.x - screen.x) as f32, (m.y - screen.y) as f32, m.width as f32, m.height as f32));
    let k = ui.system_scale().max(1.0) as f32;
    with(|s| {
        s.form = Some(form);
        s.stage = Some(stage);
        s.origin = (screen.x, screen.y);
        s.k = k;
        s.hint_rect = hint;
    });
    wire(ui, form, stage);
    // Sem dona: a janela principal pode estar escondida na bandeja.
    ui.show_owned(form, None).map_err(|e| e.to_string())?;
    ui.set_focus(stage);
    log!("AreaSelect: aberta ({}x{} em {},{}).", screen.w, screen.h, screen.x, screen.y);
    Ok(())
}

/// Fecha e avisa quem abriu, com a janela já fora da tela. O callback sai pela fila da main:
/// ele começa a gravação (pesado) e não pode rodar dentro do evento deste form.
fn finish(ui: &mut Ui, result: Option<AreaRect>) {
    let (form, cb) = with(|s| {
        s.open = false;
        s.stage = None;
        s.anchor = None;
        s.sel = None;
        (s.form.take(), s.on_selected.take())
    });
    if let Some(form) = form {
        if ui.is_open(form) {
            ui.close(form);
            // Sem trazer a janela principal para a frente (como ao fechar o editor do print).
            let _ = ui.take_activation();
        } else {
            ui.free(form);
        }
    }
    match result {
        Some(a) => log!("AreaSelect: area escolhida {}x{} em ({}, {}).", a.w, a.h, a.x, a.y),
        None => log::log("AreaSelect: cancelada."),
    }
    if let Some(cb) = cb {
        ui.set_timeout(GONE_MS, move |_| mainthread::queue(move || cb(result)));
    }
}

/// O retângulo entre dois pontos, em pixels inteiros.
fn norm(a: PointF, b: PointF) -> RectF {
    let (l, t) = (a.x.min(b.x).round(), a.y.min(b.y).round());
    RectF::new(l, t, a.x.max(b.x).round() - l, a.y.max(b.y).round() - t)
}

/// Troca a seleção e repinta só o que muda: as bordas das duas e os rótulos, não o miolo.
fn set_selection(ui: &mut Ui, new: Option<RectF>) {
    let (old, k, stage) = with(|s| (std::mem::replace(&mut s.sel, new), s.k, s.stage));
    if let (true, Some(stage)) = (old != new, stage) {
        for r in selection_edges(old, new, k) {
            ui.damage_part(stage, r);
        }
    }
}

/// O escuro com o furo da área, a borda, o rótulo do tamanho (ou a instrução, antes do 1º
/// clique).
fn paint(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
    let (sel, k, hint) = with(|s| (s.sel, s.k, s.hint_visible.then_some((s.hint_rect, s.hint_key))));
    let (w, h) = (ctx.rect.width, ctx.rect.height);
    let dim = Brush::Solid(Color::rgba(0, 0, 0, DIM_ALPHA));
    let Some(r) = sel else {
        canvas.fill_rect(RectF::new(0.0, 0.0, w, h), 0.0, &dim);
        if let Some((at, key)) = hint {
            canvas.draw_text(&lang::tr(key), at, &text_style(sx(k, 18.0), 0xFFFF_FFFF, TextAlign::Center));
        }
        return;
    };
    canvas.fill_rect(RectF::new(0.0, 0.0, w, r.y), 0.0, &dim);
    canvas.fill_rect(RectF::new(0.0, r.bottom(), w, h - r.bottom()), 0.0, &dim);
    canvas.fill_rect(RectF::new(0.0, r.y, r.x, r.height), 0.0, &dim);
    canvas.fill_rect(RectF::new(r.right(), r.y, w - r.right(), r.height), 0.0, &dim);
    // A borda tracejada por FORA da área: um fio escuro com traços brancos (contraste em
    // qualquer fundo).
    let edge = r.inflate(0.5);
    canvas.stroke_rect(edge, 0.0, &Stroke::new(Color::rgb(0x20, 0x20, 0x20), 1.0));
    let dash = sx(k, 4.0).max(2.0);
    canvas.stroke_rect(edge, 0.0, &Stroke::new(Color::WHITE, 1.0).dashed(vec![dash, dash]));
    // O tamanho, em px físicos — é o do vídeo (arredondado pro múltiplo de 16 na gravação).
    let (text, lr) = label(r, k);
    let style = text_style(sx(k, 12.0), 0xFFE6_E6E6, TextAlign::Center);
    let tw = canvas.measure_text(&text, &style).width;
    let lr = RectF::new(lr.x, lr.y, tw + 2.0 * sx(k, 7.0), lr.height);
    round_box(canvas, lr, sx(k, 5.0), 0xD914_1517, Some(0xFF2E_2F33));
    canvas.draw_text(&text, lr, &style);
}

fn wire(ui: &mut Ui, form: ComponentId, stage: ComponentId) {
    ui.on_paint(stage, |canvas, ctx, _| paint(canvas, ctx));
    ui.on(stage, "on_pointer_down", |ui, _, args| {
        let EventArgs::Pointer(e) = args else { return };
        // Arrasto já começou: um 2º "aperto" não pode reiniciar a seleção — o ponto de
        // partida é o primeiro.
        if e.button != PointerButton::Primary || with(|s| s.anchor.is_some()) {
            return;
        }
        let (origin, hint, stage) = with(|s| {
            s.anchor = Some(e.position);
            (s.origin, std::mem::replace(&mut s.hint_visible, false).then_some(s.hint_rect), s.stage)
        });
        log!("AreaSelect: arrasto comeca em ({}, {}).", e.position.x.round() as i32 + origin.0, e.position.y.round() as i32 + origin.1);
        if let (Some(r), Some(stage)) = (hint, stage) {
            ui.damage_part(stage, r);
        }
        set_selection(ui, Some(norm(e.position, e.position)));
    });
    ui.on(stage, "on_pointer_move", |ui, _, args| {
        if let (EventArgs::Pointer(e), Some(a)) = (args, with(|s| s.anchor)) {
            set_selection(ui, Some(norm(a, e.position)));
        }
    });
    ui.on(stage, "on_pointer_up", |ui, _, args| {
        let EventArgs::Pointer(e) = args else { return };
        match e.button {
            PointerButton::Secondary => finish(ui, None),
            PointerButton::Primary => {
                let (Some(a), origin) = with(|s| (s.anchor.take(), s.origin)) else { return };
                let r = norm(a, e.position);
                let (w, h) = (r.width as i32, r.height as i32);
                if w >= MIN_SIZE && h >= MIN_SIZE {
                    finish(ui, Some(AreaRect { x: r.x as i32 + origin.0, y: r.y as i32 + origin.1, w, h }));
                } else {
                    // Clique sem arrasto: volta a esperar.
                    set_selection(ui, None);
                }
            }
            _ => {}
        }
    });
    ui.on(form, "on_key_down", |ui, _, args| {
        if matches!(args, EventArgs::Key(k) if k.key == Key::Escape) {
            with(|s| s.esc = true);
            ui.suppress_key();
        }
    });
    ui.on(form, "on_key_up", |ui, _, args| {
        if matches!(args, EventArgs::Key(k) if k.key == Key::Escape) && with(|s| std::mem::take(&mut s.esc)) {
            ui.suppress_key();
            finish(ui, None);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use aylis::headless::Headless;

    /// Dois monitores, o da esquerda com x negativo.
    const SCREEN: AreaRect = AreaRect { x: -800, y: 0, w: 1600, h: 600 };

    fn opened() -> (Headless, ComponentId) {
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        let mut h = app.headless();
        begin(SCREEN, |_| {}, "Arraste para escolher a área que será gravada  •  Esc cancela");
        open(&mut h.ui, SCREEN).expect("abre");
        let form = with(|s| s.form).expect("o form");
        h.set_form(form);
        h.settle();
        (h, form)
    }

    fn at(x: f32, y: f32, button: PointerButton) -> PointerEvent {
        PointerEvent { position: PointF::new(x, y), button, click_count: 1, ..Default::default() }
    }

    /// Um clique sem arrasto volta a esperar; arrastando (de baixo para cima também), a área
    /// acompanha o mouse, e soltar termina.
    #[test]
    fn arrastar_escolhe_e_o_clique_solto_nao() {
        let _t = crate::testkit::begin();
        let (mut h, form) = opened();
        h.ui.pointer_down(form, at(100.0, 100.0, PointerButton::Primary));
        h.ui.pointer_up(form, at(102.0, 101.0, PointerButton::Primary));
        assert!(h.ui.is_open(form) && with(|s| s.open && s.sel.is_none() && !s.hint_visible));

        h.ui.pointer_down(form, at(500.0, 400.0, PointerButton::Primary));
        h.ui.pointer_move(form, at(300.0, 150.0, PointerButton::Primary));
        assert_eq!(with(|s| s.sel), Some(RectF::new(300.0, 150.0, 200.0, 250.0)));
        h.settle();
        h.ui.pointer_up(form, at(300.0, 150.0, PointerButton::Primary));
        assert!(!h.ui.is_open(form) && !is_active());
    }

    /// O Esc cancela ao subir (só se desceu aqui), e o botão direito também cancela.
    #[test]
    fn esc_e_botao_direito_cancelam() {
        let _t = crate::testkit::begin();
        let (mut h, form) = opened();
        let esc = KeyEvent { key: Key::Escape, ..Default::default() };
        h.ui.key_up(form, esc);
        assert!(h.ui.is_open(form), "um Esc apertado antes de abrir não cancela");
        h.ui.key_down(form, esc);
        h.ui.key_up(form, esc);
        assert!(!h.ui.is_open(form));

        let (mut h, form) = opened();
        h.ui.pointer_down(form, at(50.0, 50.0, PointerButton::Secondary));
        h.ui.pointer_up(form, at(50.0, 50.0, PointerButton::Secondary));
        assert!(!h.ui.is_open(form));
    }

    #[test]
    fn retangulo_em_qualquer_direcao() {
        assert_eq!(norm(PointF::new(10.4, 20.0), PointF::new(3.0, 5.6)), RectF::new(3.0, 6.0, 7.0, 14.0));
    }
}
