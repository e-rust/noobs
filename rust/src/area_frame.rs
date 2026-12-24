//! Moldura em volta da ÁREA gravada, com o botão de mover/redimensionar.
//!
//! São dois forms do Aylis, transparentes, sempre por cima e fora da captura (o
//! `capture_excluded` do `WindowSettings`):
//! * `frmAreaFrame` — a borda, por FORA da área (não entra no vídeo nem sem a exclusão). O
//!   mouse atravessa a janela; só na EDIÇÃO ela recebe o mouse e o teclado, e a área é
//!   arrastada (o meio move, as bordas redimensionam);
//! * `frmAreaButton` — o botão do canto. O mouse também o atravessa, menos com Ctrl+Shift
//!   apertados: o Ctrl+Shift+clique liga e desliga a edição. Na contagem regressiva ele mostra
//!   os segundos.
//!
//! Na edição, Enter ou Esc terminam e as setas movem 1 px (10 com Shift). Com app em tela cheia
//! na frente, somem (custam quadros por cima de um jogo).
//!
//! Main thread. Quem chama não tem o `Ui`: o estado muda na hora e as janelas o acompanham na
//! fila da tela ([`sync`]). Coordenadas em pixels FÍSICOS da área de trabalho virtual (os forms
//! são `physical_pixels`).

use std::cell::RefCell;

use aylis::core::{WindowCommand, WindowPlacement};
use aylis::prelude::*;

use crate::engine::AreaRect;
use crate::generated::{FrmAreaButton, FrmAreaButtonComponents, FrmAreaFrame, FrmAreaFrameComponents};
use crate::{log, rec_indicator};

/// Vermelho da gravação / âmbar da edição.
const RED: Color = Color::rgb(0xE5, 0x39, 0x35);
const AMBER: Color = Color::rgb(0xFF, 0xB3, 0x00);
const TICK_MS: u64 = 50;
/// A cada N tiques do teclado (= 500 ms) reavalia o "app em tela cheia".
const FULLSCREEN_EVERY: u32 = 10;
/// Menor área durante a edição, em px físicos.
const MIN_EDIT: i32 = 64;

/// `(área, final)`: `final = true` no fim de um arrasto/edição.
pub type OnChanged = fn(AreaRect, bool);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    Move,
    /// Bordas: bit 1 esquerda, 2 direita, 4 topo, 8 base.
    Resize(u8),
}

#[derive(Clone, Copy)]
struct Forms {
    frame: FrmAreaFrameComponents,
    button: FrmAreaButtonComponents,
}

#[derive(Default)]
struct State {
    /// Pedida na tela (as janelas a acompanham na fila da tela).
    active: bool,
    /// Muda a cada vez que ela aparece: o tique da vez anterior para sozinho.
    turn: u32,
    forms: Option<Forms>,
    /// As janelas já foram abertas (com um jogo na frente, só quando ele sai).
    shown: bool,
    area: AreaRect,
    /// A escala do sistema.
    k: f32,
    editing: bool,
    ctrl: bool,
    fs_hidden: bool,
    ticks: u32,
    on_changed: Option<OnChanged>,
    /// O arrasto: o que move, onde o mouse estava e a área do começo.
    drag: Option<(Drag, (i32, i32), AreaRect)>,
    /// O Esc ou o Enter desceu aqui: termina ao subir (a subida não vai para o programa de trás).
    leaving: bool,
    /// Contagem regressiva antes de a gravação começar (atraso da captura de
    /// área): o botão mostra os segundos e a edição fica travada.
    countdown: Option<u32>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

fn sx(k: f32, v: i32) -> i32 {
    (v as f32 * k.max(1.0)).round() as i32
}

/// Espaço por fora da área onde cabem a borda e as alças.
fn pad(k: f32) -> i32 {
    sx(k, 7)
}

fn border(k: f32) -> i32 {
    sx(k, 2).max(1)
}

fn button_size(k: f32) -> i32 {
    sx(k, 30)
}

/// O form é a moldura ou o botão? (Os avisos do app não vão para dentro deles.)
pub fn is_form(form: ComponentId) -> bool {
    with(|s| s.forms.is_some_and(|f| f.frame.form.id == form || f.button.form.id == form))
}

/// Mostra a moldura em volta de `area` (início da gravação de área). Só no Windows: o motor dos
/// outros sistemas ainda não grava uma área.
pub fn show(area: AreaRect, on_changed: OnChanged) {
    if !cfg!(windows) {
        return;
    }
    let turn = with(|s| {
        let (forms, shown, turn) = (s.forms.take(), s.shown, s.turn.wrapping_add(1));
        *s = State { active: true, turn, forms, shown, area, k: 1.0, on_changed: Some(on_changed), ..Default::default() };
        turn
    });
    crate::app_view::with_ui(move |ui| {
        sync(ui);
        arm(ui, turn);
    });
    log!("AreaFrame: mostrada em volta de {}x{} ({}, {}).", area.w, area.h, area.x, area.y);
}

/// Some com tudo (fim da gravação). Idempotente.
pub fn hide() {
    let was = with(|s| {
        s.editing = false;
        s.drag = None;
        s.on_changed = None;
        s.countdown = None;
        std::mem::replace(&mut s.active, false)
    });
    if was {
        crate::app_view::with_ui(sync);
        log::log("AreaFrame: escondida.");
    }
}

/// Contagem regressiva no botão (`Some(segundos)`) ou fim dela (`None`, a
/// gravação começou). Durante a contagem a moldura fica âmbar e o
/// Ctrl+Shift+clique não abre a edição: ainda não há gravação pra ajustar.
pub fn set_countdown(n: Option<u32>) {
    if with(|s| s.active && std::mem::replace(&mut s.countdown, n) != n) {
        crate::app_view::with_ui(repaint);
    }
}

fn set(ui: &mut Ui, id: ComponentId, prop: &str, value: impl Into<PropValue>) {
    if let Err(e) = ui.set_prop(id, prop, value) {
        log!("AreaFrame: {prop} nao mudou ({e}).");
    }
}

/// As janelas acompanham o estado: abrem em volta da área, ou fecham.
fn sync(ui: &mut Ui) {
    if !with(|s| s.active) {
        close(ui);
        return;
    }
    let k = ui.system_scale().max(1.0) as f32;
    with(|s| s.k = k);
    if with(|s| s.forms.is_none()) {
        if let Err(e) = create(ui) {
            log!("AreaFrame: os forms nao abriram ({e}).");
            with(|s| s.active = false);
            close(ui);
            return;
        }
    }
    let fs = rec_indicator::fullscreen_app_active();
    with(|s| s.fs_hidden = fs);
    if !fs {
        layout(ui);
    }
    repaint(ui);
}

fn create(ui: &mut Ui) -> Result<(), String> {
    let form = FrmAreaFrame::create(ui).map_err(|e| e.to_string())?;
    let frame = FrmAreaFrame::components_of(ui, form).ok_or("os componentes do frmAreaFrame")?;
    let form = FrmAreaButton::create(ui).map_err(|e| e.to_string())?;
    let button = FrmAreaButton::components_of(ui, form).ok_or("os componentes do frmAreaButton")?;
    let forms = Forms { frame, button };
    with(|s| {
        s.forms = Some(forms);
        s.shown = false;
    });
    wire(ui, forms);
    Ok(())
}

fn close(ui: &mut Ui) {
    let Some(f) = with(|s| {
        s.shown = false;
        s.forms.take()
    }) else {
        return;
    };
    for id in [f.button.form.id, f.frame.form.id] {
        if ui.is_open(id) {
            ui.close(id);
        } else {
            ui.free(id);
        }
    }
    // Sem trazer a janela principal para a frente (como o print fixado).
    let _ = ui.take_activation();
}

/// Repinta as duas janelas e acerta o apagado do botão.
fn repaint(ui: &mut Ui) {
    let Some(f) = with(|s| s.forms) else { return };
    // Sem Ctrl+Shift o botão fica mais apagado: lembra que não é clicável.
    let lit = with(|s| s.ctrl || s.editing || s.countdown.is_some());
    set(ui, f.button.pnlAreaButton.id, "opacity", if lit { 1.0 } else { 0.6 });
    ui.damage(f.frame.pnlAreaFrame.id);
    ui.damage(f.button.pnlAreaButton.id);
}

/// Põe as janelas em volta da área atual (abrindo, ou de volta), sem tomar o foco.
fn layout(ui: &mut Ui) {
    let Some(f) = with(|s| s.forms) else { return };
    let (area, k) = with(|s| (s.area, s.k));
    let (p, n) = (pad(k), button_size(k));
    let (x, y) = button_pos(area, k, crate::screenshot::virtual_screen());
    let places = [
        (f.frame.form.id, AreaRect { x: area.x - p, y: area.y - p, w: area.w + 2 * p, h: area.h + 2 * p }),
        (f.button.form.id, AreaRect { x, y, w: n, h: n }),
    ];
    let shown = with(|s| std::mem::replace(&mut s.shown, true));
    for (form, r) in places {
        let (width, height) = (r.w.max(1) as u32, r.h.max(1) as u32);
        if shown {
            ui.window_command(form, WindowCommand::Place { monitor: usize::MAX, x: r.x, y: r.y, width, height, activate: false });
            continue;
        }
        if let Some(cb) = ui.control_mut(form) {
            cb.set_size(width as f32, height as f32);
        }
        ui.set_window_placement(form, WindowPlacement { x: r.x, y: r.y, width, height, ..Default::default() });
        if let Err(e) = ui.show_owned(form, None) {
            log!("AreaFrame: a janela nao abriu ({e}).");
        }
    }
}

/// Canto superior direito, por fora; sem espaço acima, por baixo; sem
/// nenhum dos dois (área da altura da tela), dentro do canto.
fn button_pos(area: AreaRect, k: f32, vs: AreaRect) -> (i32, i32) {
    let (n, p, gap) = (button_size(k), pad(k), sx(k, 2));
    let x = (area.x + area.w - n).clamp(vs.x, (vs.x + vs.w - n).max(vs.x));
    let above = area.y - p - gap - n;
    if above >= vs.y {
        return (x, above);
    }
    let below = area.y + area.h + p + gap;
    if below + n <= vs.y + vs.h {
        return (x, below);
    }
    (x - gap, area.y + gap)
}

// ---------------------------------------------------------------------------
// Desenho
// ---------------------------------------------------------------------------

/// A borda e, na edição, as alças: tudo por fora da área. Pelo tamanho da janela (`rect`), que
/// no meio de um arrasto pode estar um passo atrás do da área.
fn paint_frame(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
    let (k, editing, counting) = with(|s| (s.k, s.editing, s.countdown.is_some()));
    let (p, b) = (pad(k) as f32, border(k) as f32);
    let area = RectF::new(p, p, ctx.rect.width - 2.0 * p, ctx.rect.height - 2.0 * p);
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }
    let brush = Brush::Solid(if editing || counting { AMBER } else { RED });
    let o = area.inflate(b);
    for r in [
        RectF::new(o.x, o.y, o.width, b),
        RectF::new(o.x, area.bottom(), o.width, b),
        RectF::new(o.x, area.y, b, area.height),
        RectF::new(area.right(), area.y, b, area.height),
    ] {
        canvas.fill_rect(r, 0.0, &brush);
    }
    if !editing {
        return;
    }
    // O véu quase invisível que recebe o mouse na edição. Escurecer escondia justamente o
    // conteúdo; a moldura âmbar e as alças já dizem que a área está em edição.
    canvas.fill_rect(RectF::new(0.0, 0.0, ctx.rect.width, ctx.rect.height), 0.0, &Brush::Solid(Color::rgba(0x20, 0x20, 0x20, 1)));
    // As alças nos cantos e no meio de cada lado.
    let (cx, cy) = (area.center().x - p / 2.0, area.center().y - p / 2.0);
    for (x, y) in [(0.0, 0.0), (area.right(), 0.0), (0.0, area.bottom()), (area.right(), area.bottom()), (cx, 0.0), (cx, area.bottom()), (0.0, cy), (area.right(), cy)] {
        canvas.fill_rect(RectF::new(x.round(), y.round(), p, p), 0.0, &brush);
    }
}

/// O botão: o anel, o fundo e o ícone (mover, concluir ou os segundos que faltam).
fn paint_button(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
    let (editing, ctrl, countdown) = with(|s| (s.editing, s.ctrl, s.countdown));
    let n = ctx.rect.width.min(ctx.rect.height);
    // Anel: âmbar editando, branco com Ctrl+Shift (clicável), vermelho parado.
    let ring = if editing || countdown.is_some() { AMBER } else if ctrl { Color::WHITE } else { RED };
    let full = RectF::new(0.0, 0.0, n, n);
    canvas.fill_ellipse(full, &Brush::Solid(ring));
    canvas.fill_ellipse(full.inflate(-n * 0.12), &Brush::Solid(Color::rgb(0x1E, 0x1E, 0x1E)));
    if let Some(left) = countdown {
        let text = left.to_string();
        let size = if text.len() > 1 { n * 0.38 } else { n * 0.5 };
        let style = TextStyle {
            font: FontSpec { family: "Segoe UI".into(), size, weight: FontWeight::Bold, ..Default::default() },
            color: Color::WHITE,
            h_align: TextAlign::Center,
            v_align: TextAlign::Center,
            ..Default::default()
        };
        canvas.draw_text(&text, full, &style);
        return;
    }
    let mut pen = Stroke::new(Color::WHITE, (n * 0.08).max(1.5));
    pen.cap = LineCap::Round;
    let c = n / 2.0;
    let mut line = |x1: f32, y1: f32, x2: f32, y2: f32| canvas.draw_line(PointF::new(x1, y1), PointF::new(x2, y2), &pen);
    if editing {
        // Concluir: ✓.
        line(c - n * 0.18, c, c - n * 0.04, c + n * 0.14);
        line(c - n * 0.04, c + n * 0.14, c + n * 0.2, c - n * 0.14);
        return;
    }
    // Mover/redimensionar: cruz com setas.
    let (r, a) = (n * 0.24, n * 0.08);
    line(c - r, c, c + r, c);
    line(c, c - r, c, c + r);
    for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        let (tx, ty) = (c + dx * r, c + dy * r);
        // Duas pernas da seta, perpendiculares ao eixo.
        line(tx, ty, tx - dx * a + dy * a, ty - dy * a + dx * a);
        line(tx, ty, tx - dx * a - dy * a, ty - dy * a - dx * a);
    }
}

// ---------------------------------------------------------------------------
// O tique: Ctrl+Shift e a tela cheia
// ---------------------------------------------------------------------------

fn arm(ui: &mut Ui, turn: u32) {
    ui.set_timeout(TICK_MS, move |ui| {
        if with(|s| s.active && s.turn == turn) {
            tick(ui);
            arm(ui, turn);
        }
    });
}

/// 50 ms: Ctrl+Shift apertados AGORA (também com outro programa na frente) liberam o botão; a
/// cada 500 ms, tela cheia.
fn tick(ui: &mut Ui) {
    let Some(f) = with(|s| s.forms) else { return };
    let keys = ui.modifier_keys();
    // Na contagem regressiva o botão não vira clicável (nada pra editar ainda).
    let ctrl = keys.ctrl && keys.shift && with(|s| s.countdown.is_none());
    if with(|s| std::mem::replace(&mut s.ctrl, ctrl)) != ctrl {
        set(ui, f.button.wsAreaButton.id, "click_through", !ctrl);
        repaint(ui);
    }
    let check = with(|s| {
        s.ticks = s.ticks.wrapping_add(1);
        s.ticks % FULLSCREEN_EVERY == 0
    });
    if !check {
        return;
    }
    let fs = rec_indicator::fullscreen_app_active();
    let was = with(|s| std::mem::replace(&mut s.fs_hidden, fs));
    let ids = [f.frame.form.id, f.button.form.id];
    if fs {
        if !was {
            for id in ids.into_iter().filter(|_| with(|s| s.shown)) {
                ui.window_command(id, WindowCommand::Hide);
            }
            log!("AreaFrame: escondida (app em tela cheia: {}).", rec_indicator::foreground_desc());
        }
        return;
    }
    if was {
        log::log("AreaFrame: de volta (saiu a tela cheia).");
        layout(ui);
    }
    // Outra janela "sempre por cima" ativada depois passa na frente da
    // moldura (e ela ficava escondida atrás do programa gravado): volta pro
    // topo, com o botão por último, por cima do véu da edição. Só fora da tela cheia — por
    // cima de jogo custa quadros.
    for id in ids {
        ui.window_command(id, WindowCommand::UpdateLevel);
    }
}

// ---------------------------------------------------------------------------
// Modo de edição
// ---------------------------------------------------------------------------

fn begin_edit(ui: &mut Ui) {
    let Some(f) = with(|s| s.forms.filter(|_| s.active)) else { return };
    with(|s| {
        s.editing = true;
        s.drag = None;
        s.leaving = false;
    });
    set(ui, f.frame.wsAreaFrame.id, "click_through", false);
    ui.window_command(f.frame.form.id, WindowCommand::BringToFront);
    // O botão fica por cima do véu.
    ui.window_command(f.button.form.id, WindowCommand::UpdateLevel);
    ui.set_focus(f.frame.pnlAreaFrame.id);
    repaint(ui);
    log::log("AreaFrame: edicao ligada (Ctrl+Shift+clique no botao).");
}

fn end_edit(ui: &mut Ui) {
    let (area, cb) = with(|s| {
        s.editing = false;
        s.drag = None;
        s.leaving = false;
        (s.area, s.on_changed)
    });
    if let Some(f) = with(|s| s.forms) {
        set(ui, f.frame.wsAreaFrame.id, "click_through", true);
        // Escondida, o Windows devolve o teclado ao programa de antes; ela volta sem tomá-lo.
        ui.window_command(f.frame.form.id, WindowCommand::Hide);
        if !with(|s| s.fs_hidden) {
            layout(ui);
        }
    }
    repaint(ui);
    log!("AreaFrame: edicao encerrada — area {}x{} em ({}, {}).", area.w, area.h, area.x, area.y);
    if let Some(cb) = cb {
        cb(area, true);
    }
}

/// Aplica uma área nova: janelas + engine (ao vivo).
fn set_area(ui: &mut Ui, new: AreaRect) {
    if with(|s| std::mem::replace(&mut s.area, new)) == new {
        return;
    }
    layout(ui);
    if let Some(cb) = with(|s| s.on_changed) {
        cb(new, false);
    }
}

/// Avisa a área final (fim de um arrasto ou de um passo das setas).
fn settled() {
    let (area, cb) = with(|s| (s.area, s.on_changed));
    if let Some(cb) = cb {
        cb(area, true);
    }
}

/// Zona sob o mouse na janela da moldura: bordas (com folga) redimensionam, o meio move.
fn hit(at: PointF, area: AreaRect, k: f32) -> Drag {
    let p = pad(k);
    let m = (p + sx(k, 6)) as f32;
    let (w, h) = ((area.w + 2 * p) as f32, (area.h + 2 * p) as f32);
    let mut bits = 0u8;
    if at.x < m {
        bits |= 1;
    } else if at.x >= w - m {
        bits |= 2;
    }
    if at.y < m {
        bits |= 4;
    } else if at.y >= h - m {
        bits |= 8;
    }
    if bits == 0 {
        Drag::Move
    } else {
        Drag::Resize(bits)
    }
}

fn cursor_for(d: Drag) -> &'static str {
    match d {
        Drag::Move => "move",
        Drag::Resize(1) | Drag::Resize(2) => "resize_horizontal",
        Drag::Resize(4) | Drag::Resize(8) => "resize_vertical",
        Drag::Resize(5) | Drag::Resize(10) => "resize_nw_se",
        Drag::Resize(_) => "resize_ne_sw",
    }
}

/// Área nova a partir do arrasto (`dx`,`dy` desde o início), presa na área
/// de trabalho virtual e com tamanho mínimo.
fn drag_area(start: AreaRect, kind: Drag, dx: i32, dy: i32, vs: AreaRect) -> AreaRect {
    let (left, top, right, bottom) = (vs.x, vs.y, vs.x + vs.w, vs.y + vs.h);
    let Drag::Resize(bits) = kind else {
        let x = (start.x + dx).clamp(left, (right - start.w).max(left));
        let y = (start.y + dy).clamp(top, (bottom - start.h).max(top));
        return AreaRect { x, y, ..start };
    };
    let (mut l, mut t, mut r, mut b) = (start.x, start.y, start.x + start.w, start.y + start.h);
    if bits & 1 != 0 {
        l = (l + dx).max(left).min(r - MIN_EDIT);
    }
    if bits & 2 != 0 {
        r = (r + dx).min(right).max(l + MIN_EDIT);
    }
    if bits & 4 != 0 {
        t = (t + dy).max(top).min(b - MIN_EDIT);
    }
    if bits & 8 != 0 {
        b = (b + dy).min(bottom).max(t + MIN_EDIT);
    }
    AreaRect { x: l, y: t, w: r - l, h: b - t }
}

/// O passo de uma seta (10 px com Shift), ou `None` se a tecla é outra.
fn arrow(k: &KeyEvent) -> Option<(i32, i32)> {
    let step = if k.modifiers.shift { 10 } else { 1 };
    Some(match k.key {
        Key::Left => (-step, 0),
        Key::Right => (step, 0),
        Key::Up => (0, -step),
        Key::Down => (0, step),
        _ => return None,
    })
}

fn wire(ui: &mut Ui, f: Forms) {
    let (frame, form, button) = (f.frame.pnlAreaFrame.id, f.frame.form.id, f.button.pnlAreaButton.id);
    ui.on_paint(frame, |canvas, ctx, _| paint_frame(canvas, ctx));
    ui.on_paint(button, |canvas, ctx, _| paint_button(canvas, ctx));
    ui.on(button, "on_pointer_up", |ui, _, args| {
        let EventArgs::Pointer(e) = args else { return };
        // Só chega aqui com Ctrl+Shift apertados (sem eles o mouse atravessa); confere de novo
        // pra um clique "atrasado" não valer depois de soltar as teclas.
        let keys = ui.modifier_keys();
        if e.button != PointerButton::Primary || !(keys.ctrl && keys.shift) || with(|s| s.countdown.is_some()) {
            return;
        }
        if with(|s| s.editing) {
            end_edit(ui);
        } else {
            begin_edit(ui);
        }
    });
    ui.on(frame, "on_pointer_down", |_, _, args| {
        let EventArgs::Pointer(e) = args else { return };
        if e.button != PointerButton::Primary || !with(|s| s.editing) {
            return;
        }
        // Na tela, não na janela, que anda junto com o arrasto. O ponto é o do clique: o cursor
        // de agora já pode ter andado, e a área ficaria atrás do mouse.
        with(|s| {
            let p = pad(s.k);
            let from = (s.area.x - p + e.position.x.round() as i32, s.area.y - p + e.position.y.round() as i32);
            s.drag = Some((hit(e.position, s.area, s.k), from, s.area));
        });
    });
    ui.on(frame, "on_pointer_move", move |ui, _, args| {
        let EventArgs::Pointer(e) = args else { return };
        if !with(|s| s.editing) {
            return;
        }
        match (with(|s| s.drag), ui.cursor_position()) {
            (Some((kind, from, start)), Some(c)) => set_area(ui, drag_area(start, kind, c.x - from.0, c.y - from.1, crate::screenshot::virtual_screen())),
            (Some(_), None) => {}
            (None, _) => {
                let kind = with(|s| hit(e.position, s.area, s.k));
                set(ui, frame, "cursor", cursor_for(kind));
            }
        }
    });
    ui.on(frame, "on_pointer_up", |_, _, _| {
        if with(|s| s.drag.take()).is_some() {
            settled();
        }
    });
    ui.on(form, "on_key_down", |ui, _, args| {
        let EventArgs::Key(k) = args else { return };
        if !with(|s| s.editing) {
            return;
        }
        if matches!(k.key, Key::Enter | Key::Escape) {
            with(|s| s.leaving = true);
            ui.suppress_key();
        } else if let Some((dx, dy)) = arrow(k) {
            let start = with(|s| s.area);
            set_area(ui, drag_area(start, Drag::Move, dx, dy, crate::screenshot::virtual_screen()));
            settled();
            ui.suppress_key();
        }
    });
    ui.on(form, "on_key_up", |ui, _, args| {
        if matches!(args, EventArgs::Key(k) if matches!(k.key, Key::Enter | Key::Escape)) && with(|s| std::mem::take(&mut s.leaving)) {
            ui.suppress_key();
            end_edit(ui);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const VS: AreaRect = AreaRect { x: -1920, y: 0, w: 3840, h: 1080 };

    #[test]
    fn mover_fica_dentro_da_area_de_trabalho() {
        let a = AreaRect { x: 100, y: 100, w: 400, h: 300 };
        assert_eq!(drag_area(a, Drag::Move, 50, -20, VS), AreaRect { x: 150, y: 80, w: 400, h: 300 });
        // Arrastar pra fora encosta na borda sem mudar o tamanho.
        assert_eq!(drag_area(a, Drag::Move, 5000, 5000, VS), AreaRect { x: 1520, y: 780, w: 400, h: 300 });
        assert_eq!(drag_area(a, Drag::Move, -9000, 0, VS), AreaRect { x: -1920, y: 100, w: 400, h: 300 });
    }

    #[test]
    fn redimensionar_respeita_o_minimo_e_a_borda_oposta() {
        let a = AreaRect { x: 100, y: 100, w: 400, h: 300 };
        // Canto inferior direito +50/+40.
        assert_eq!(drag_area(a, Drag::Resize(2 | 8), 50, 40, VS), AreaRect { x: 100, y: 100, w: 450, h: 340 });
        // Borda esquerda passando da direita: para no mínimo, direita fixa.
        assert_eq!(drag_area(a, Drag::Resize(1), 1000, 0, VS), AreaRect { x: 500 - MIN_EDIT, y: 100, w: MIN_EDIT, h: 300 });
        // Topo além da tela: preso no topo.
        assert_eq!(drag_area(a, Drag::Resize(4), 0, -500, VS), AreaRect { x: 100, y: 0, w: 400, h: 400 });
    }

    #[test]
    fn as_bordas_redimensionam_e_o_meio_move() {
        let a = AreaRect { x: 0, y: 0, w: 400, h: 300 };
        assert_eq!(hit(PointF::new(200.0, 150.0), a, 1.0), Drag::Move);
        assert_eq!(hit(PointF::new(2.0, 2.0), a, 1.0), Drag::Resize(1 | 4));
        assert_eq!(hit(PointF::new(410.0, 150.0), a, 1.0), Drag::Resize(2));
        assert_eq!(hit(PointF::new(200.0, 310.0), a, 1.0), Drag::Resize(8));
    }

    #[test]
    fn botao_acima_abaixo_ou_dentro() {
        assert_eq!(button_pos(AreaRect { x: 100, y: 100, w: 400, h: 300 }, 1.0, VS), (470, 61));
        assert_eq!(button_pos(AreaRect { x: 100, y: 0, w: 400, h: 300 }, 1.0, VS), (470, 309));
        assert_eq!(button_pos(AreaRect { x: 0, y: 0, w: 1920, h: 1080 }, 1.0, VS), (1888, 2));
    }

    thread_local! {
        static LAST: Cell<Option<(AreaRect, bool)>> = const { Cell::new(None) };
    }

    /// As janelas nascem em volta da área, fora da captura e com o mouse atravessando; a edição
    /// recebe o mouse, as setas movem e o Esc termina ao subir, voltando a atravessar.
    #[test]
    fn abre_edita_pelo_teclado_e_fecha() {
        let _t = crate::testkit::begin();
        rec_indicator::set_fullscreen_detect(false);
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        let mut h = app.headless();
        let area = AreaRect { x: 300, y: 200, w: 400, h: 300 };
        with(|s| *s = State { active: true, turn: 1, area, k: 1.0, on_changed: Some(|a, done| LAST.with(|l| l.set(Some((a, done))))), ..Default::default() });
        sync(&mut h.ui);
        let f = with(|s| s.forms).expect("os forms");
        let frame = f.frame.form.id;
        h.set_form(frame);
        h.settle();
        assert!(is_form(frame) && is_form(f.button.form.id));
        for form in [frame, f.button.form.id] {
            let o = h.ui.window_options(form);
            assert!(h.ui.is_open(form) && o.capture_excluded && o.click_through && !o.alt_tab);
        }
        let p = pad(with(|s| s.k));
        let at = h.ui.window_placement(frame).expect("o lugar");
        assert_eq!((at.x, at.y, at.width as i32), (300 - p, 200 - p, 400 + 2 * p));

        begin_edit(&mut h.ui);
        h.settle();
        assert!(!h.ui.window_options(frame).click_through);
        h.ui.key_down(frame, KeyEvent { key: Key::Right, modifiers: Modifiers { shift: true, ..Default::default() }, ..Default::default() });
        assert_eq!(LAST.with(|l| l.get()), Some((AreaRect { x: 310, ..area }, true)));
        h.ui.key_down(frame, KeyEvent { key: Key::Escape, ..Default::default() });
        assert!(with(|s| s.editing), "só termina ao subir");
        h.ui.key_up(frame, KeyEvent { key: Key::Escape, ..Default::default() });
        h.settle();
        assert!(!with(|s| s.editing) && h.ui.window_options(frame).click_through);

        with(|s| s.active = false);
        sync(&mut h.ui);
        h.settle();
        assert!(!h.ui.is_open(frame) && !h.ui.is_open(f.button.form.id));
    }
}
