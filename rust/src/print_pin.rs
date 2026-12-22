//! O print fixado na tela (o alfinete do editor, ou Ctrl+P): uma janelinha só com a imagem, sem
//! borda e sempre por cima das outras, que nasce onde o print foi tirado. Nada é gravado até o
//! usuário pedir. Podem ficar várias abertas, cada uma no seu `frmPin`.
//!
//! * arrastar move; a roda (ou + e −) muda o tamanho e Ctrl+0 volta ao real;
//! * Ctrl+C copia e Ctrl+S salva na pasta dos prints, sempre no tamanho real;
//! * Esc, o duplo clique ou o × (aparece com o mouse em cima) fecham.
//!
//! O form é em pixels físicos: no tamanho real, 1 pixel do print é 1 pixel da tela. Ele não toma
//! o foco ao abrir (o teclado continua no programa de antes); um clique nele o ativa.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use aylis::core::{WindowCommand, WindowPlacement};
use aylis::prelude::*;

use crate::engine::AreaRect;
use crate::generated::FrmPin;
use crate::screenshot::{self, Shot};
use crate::{bridge, lang, log};

/// Quanto cada dente da roda muda o tamanho.
const STEP: f32 = 1.1;
const SCALE_MIN: f32 = 0.1;
const SCALE_MAX: f32 = 5.0;
/// O menor lado da janela, em pixels: menos que isso não dá para pegar de volta.
const MIN_SIDE: f32 = 32.0;

thread_local! {
    static OPEN: RefCell<Vec<ComponentId>> = const { RefCell::new(Vec::new()) };
}

/// O form é um print fixado? (Os avisos do app não vão para dentro dele: `app_view::show_toast`.)
pub fn is_pin(form: ComponentId) -> bool {
    OPEN.with_borrow(|o| o.contains(&form))
}

struct Pin {
    form: ComponentId,
    shot: Shot,
    scale: Cell<f32>,
    /// O Esc desceu aqui: fecha ao subir (a subida não vai para o programa de trás).
    esc: Cell<bool>,
}

/// Fixa `shot` na tela. `on_screen`: a área dele é a da tela, e ele nasce em cima dela; senão
/// (um print da galeria), no meio do monitor do mouse, reduzido se não couber.
pub fn open(shot: Shot, on_screen: bool) {
    crate::app_view::with_ui(move |ui| match show(ui, shot, on_screen) {
        Ok(_) => crate::view::call(|v| {
            v.toast(&lang::tr("Print fixado na tela"), &lang::tr("Arraste para mover; a roda muda o tamanho; Esc ou duplo clique fecha."), false, 0)
        }),
        Err(e) => {
            log!("Print: nao fixou na tela ({e}).");
            bridge::post_error(lang::tr("Não foi possível fixar o print na tela."));
        }
    });
}

/// A escala presa nos limites, para um print `w`×`h`: o lado menor não passa de [`MIN_SIDE`]
/// para baixo (um print já menor que isso fica no tamanho real).
fn clamped(scale: f32, w: i32, h: i32) -> f32 {
    let floor = (MIN_SIDE / w.min(h).max(1) as f32).min(1.0).max(SCALE_MIN);
    scale.clamp(floor, SCALE_MAX)
}

fn sized(w: i32, h: i32, scale: f32) -> (f32, f32) {
    ((w as f32 * scale).round().max(1.0), (h as f32 * scale).round().max(1.0))
}

/// Onde a janela nasce e a escala, para um print que não veio da tela: no meio da área útil
/// `work`, sem passar de 80% dela.
fn centered(w: i32, h: i32, work: AreaRect) -> (i32, i32, f32) {
    let fit = (work.w as f32 * 0.8 / w as f32).min(work.h as f32 * 0.8 / h as f32).min(1.0);
    let scale = clamped(fit, w, h);
    let (sw, sh) = sized(w, h, scale);
    (work.x + (work.w - sw as i32) / 2, work.y + (work.h - sh as i32) / 2, scale)
}

fn show(ui: &mut Ui, shot: Shot, on_screen: bool) -> Result<ComponentId, String> {
    let (w, h) = (shot.area.w, shot.area.h);
    if w <= 0 || h <= 0 || shot.rgba.len() != w as usize * h as usize * 4 {
        return Err(format!("imagem {w}x{h} invalida"));
    }
    let (x, y, scale) = if on_screen {
        (shot.area.x, shot.area.y, 1.0)
    } else {
        let index = ui.cursor_position().and_then(|c| c.monitor).unwrap_or(0);
        let work = ui.monitors().get(index).map_or(AreaRect { x: 0, y: 0, w: 1280, h: 720 }, |m| AreaRect { x: m.work_x, y: m.work_y, w: m.work_width as i32, h: m.work_height as i32 });
        centered(w, h, work)
    };
    // Um form por print: o `FrmPin::create` devolveria o que já está aberto.
    let form = ui.create_form_instance("frmPin").map_err(|e| e.to_string())?;
    let f = FrmPin::components_of(ui, form).ok_or("os componentes do frmPin")?;
    let (fw, fh) = sized(w, h, scale);
    if let Some(cb) = ui.control_mut(form) {
        cb.set_size(fw, fh);
    }
    if let Some(v) = ui.get_mut::<ImageView>(f.imgPin.id) {
        v.set_picture(Some(aylis::prelude::Image::rgba(w as u32, h as u32, shot.rgba.clone())));
    }
    // O form é em pixels: o × e o contorno acompanham a escala do sistema.
    let k = (ui.system_scale() as f32).max(1.0);
    let (side, gap) = ((28.0 * k).round(), (4.0 * k).round());
    if let Some(cb) = ui.control_mut(f.btnPinClose.id) {
        cb.set_rect(fw - side - gap, gap, side, side);
    }
    let _ = ui.set_prop(f.btnPinClose.id, "icon_size", f64::from((14.0 * k).round()));
    let _ = ui.set_prop(f.recPin.id, "stroke_width", f64::from(k.round()));
    let pin = Rc::new(Pin { form, shot, scale: Cell::new(scale), esc: Cell::new(false) });
    wire(ui, &pin, f.imgPin.id, f.btnPinClose.id);
    ui.set_window_placement(form, WindowPlacement { x, y, width: fw as u32, height: fh as u32, ..Default::default() });
    // Sem dona, como o editor do print: a janela principal pode estar escondida na bandeja.
    ui.show_owned(form, None).map_err(|e| e.to_string())?;
    OPEN.with_borrow_mut(|o| {
        o.retain(|&f| ui.is_open(f));
        o.push(form);
    });
    log!("Print: {w}x{h} fixado na tela em ({x}, {y}), escala {scale:.2}.");
    Ok(form)
}

fn wire(ui: &mut Ui, pin: &Rc<Pin>, image: ComponentId, button: ComponentId) {
    let form = pin.form;
    ui.on(image, "on_pointer_down", move |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            // O segundo clique é do duplo, que fecha: não começa outro arrasto.
            if e.button == PointerButton::Primary && e.click_count < 2 {
                ui.window_command(form, WindowCommand::StartDrag);
            }
        }
    });
    ui.on(image, "on_dbl_click", move |ui, _, _| close(ui, form));
    let p = pin.clone();
    ui.on(image, "on_wheel", move |ui, _, args| {
        if let EventArgs::Wheel(e) = args {
            if e.delta.y != 0.0 {
                // Pelo quanto rolou: o touchpad manda muitos pedaços pequenos, não dentes.
                zoom(ui, &p, p.scale.get() * STEP.powf((e.delta.y / WHEEL_LINE).clamp(-3.0, 3.0)));
            }
        }
    });
    ui.on(button, "on_click", move |ui, _, _| close(ui, form));
    ui.on(form, "on_pointer_enter_within", move |ui, _, _| {
        let _ = ui.set_prop(button, "visible", true);
    });
    ui.on(form, "on_pointer_leave_within", move |ui, _, _| {
        let _ = ui.set_prop(button, "visible", false);
    });
    let p = pin.clone();
    ui.on(form, "on_key_down", move |ui, _, args| {
        if let EventArgs::Key(k) = args {
            if key_down(ui, &p, k) {
                ui.suppress_key();
            }
        }
    });
    let p = pin.clone();
    ui.on(form, "on_key_up", move |ui, _, args| {
        if matches!(args, EventArgs::Key(k) if k.key == Key::Escape) && p.esc.take() {
            ui.suppress_key();
            close(ui, form);
        }
    });
}

/// `true`: a tecla era daqui.
fn key_down(ui: &mut Ui, pin: &Pin, k: &KeyEvent) -> bool {
    let copy = || Shot { area: pin.shot.area, rgba: pin.shot.rgba.clone() };
    match k.key {
        Key::Escape => pin.esc.set(true),
        Key::Char('c' | 'C') if k.modifiers.ctrl => screenshot::deliver_copy(copy()),
        Key::Char('s' | 'S') if k.modifiers.ctrl => screenshot::deliver(copy(), bridge::recording::print_dir(), false),
        Key::Char('0') if k.modifiers.ctrl => zoom(ui, pin, 1.0),
        Key::Char('+' | '=') => zoom(ui, pin, pin.scale.get() * STEP),
        Key::Char('-') => zoom(ui, pin, pin.scale.get() / STEP),
        _ => return false,
    }
    true
}

/// Muda o tamanho da janela (o canto de cima à esquerda fica).
fn zoom(ui: &mut Ui, pin: &Pin, scale: f32) {
    let (w, h) = (pin.shot.area.w, pin.shot.area.h);
    let scale = clamped(scale, w, h);
    if scale == pin.scale.replace(scale) {
        return;
    }
    let (fw, fh) = sized(w, h, scale);
    let _ = ui.set_prop(pin.form, "width", f64::from(fw));
    let _ = ui.set_prop(pin.form, "height", f64::from(fh));
}

fn close(ui: &mut Ui, form: ComponentId) {
    ui.close(form);
    // Sem trazer a janela principal para a frente (como ao fechar o editor do print).
    let _ = ui.take_activation();
    log!("Print: fixado fechado.");
}

#[cfg(test)]
mod tests {
    use super::*;
    use aylis::headless::Headless;

    fn shot(area: AreaRect) -> Shot {
        Shot { area, rgba: [40, 90, 200, 255].repeat((area.w * area.h) as usize) }
    }

    fn pinned(area: AreaRect, on_screen: bool) -> (Headless, ComponentId) {
        let mut app = aylis::Application::bundled(crate::PROJECT).unwrap();
        crate::generated::register(&mut app.ui);
        let mut h = app.headless();
        let form = show(&mut h.ui, shot(area), on_screen).expect("fixa");
        h.set_form(form);
        h.settle();
        (h, form)
    }

    fn size(h: &Headless, form: ComponentId) -> (f32, f32) {
        h.ui.control(form).map(|c| (c.width(), c.height())).unwrap()
    }

    fn press(h: &mut Headless, form: ComponentId, clicks: u32) {
        for _ in 0..clicks {
            let e = PointerEvent { position: PointF::new(100.0, 100.0), button: PointerButton::Primary, click_count: 1, ..Default::default() };
            h.ui.pointer_move(form, e);
            h.ui.pointer_down(form, e);
            h.ui.pointer_up(form, e);
        }
        h.settle();
    }

    /// Nasce em cima da área do print, no tamanho real, sempre por cima e sem dona; apertar
    /// arrasta a janela; a roda e as teclas mudam o tamanho, com a proporção; o Esc fecha ao subir.
    #[test]
    fn fixa_no_lugar_move_e_muda_o_tamanho() {
        let _t = crate::testkit::begin();
        let (mut h, form) = pinned(AreaRect { x: -1500, y: 200, w: 400, h: 200 }, true);
        let at = h.ui.window_placement(form).expect("o lugar");
        assert_eq!((at.x, at.y, at.width, at.height), (-1500, 200, 400, 200));
        assert_eq!(size(&h, form), (400.0, 200.0));
        assert_eq!(h.ui.get_prop(form, "topmost").ok(), Some(PropValue::Bool(true)));

        h.ui.take_window_commands();
        press(&mut h, form, 1);
        assert!(h.ui.take_window_commands().contains(&(form, WindowCommand::StartDrag)), "arrastar move a janela");

        h.ui.wheel(form, WheelEvent { position: PointF::new(100.0, 100.0), delta: PointF::new(0.0, WHEEL_LINE), lines: true, ..Default::default() });
        h.settle();
        assert_eq!(size(&h, form), (440.0, 220.0));
        assert!(h.ui.take_window_commands().contains(&(form, WindowCommand::ApplySize)), "a janela acompanha o form");
        h.press_with(KeyEvent { key: Key::Char('0'), modifiers: Modifiers { ctrl: true, ..Default::default() }, ..Default::default() });
        assert_eq!(size(&h, form), (400.0, 200.0));

        h.press(Key::Escape);
        h.settle();
        assert!(!h.ui.is_open(form), "o Esc fecha");
    }

    /// Cada print fixado tem a sua janela: o segundo não toma o lugar do primeiro, e fechar um
    /// deixa o outro.
    #[test]
    fn varios_ao_mesmo_tempo() {
        let _t = crate::testkit::begin();
        let (mut h, a) = pinned(AreaRect { x: 10, y: 20, w: 300, h: 200 }, true);
        let b = show(&mut h.ui, shot(AreaRect { x: 50, y: 60, w: 200, h: 100 }), true).expect("o segundo");
        h.settle();
        assert_ne!(a, b);
        assert!(is_pin(a) && is_pin(b));
        assert_eq!((size(&h, a), size(&h, b)), ((300.0, 200.0), (200.0, 100.0)));
        assert_eq!(h.ui.window_placement(a).map(|p| (p.x, p.y)), Some((10, 20)));
        assert_eq!(h.ui.window_placement(b).map(|p| (p.x, p.y)), Some((50, 60)));
        close(&mut h.ui, b);
        h.settle();
        assert!(h.ui.is_open(a) && !h.ui.is_open(b));
    }

    /// O duplo clique fecha.
    #[test]
    fn duplo_clique_fecha() {
        let _t = crate::testkit::begin();
        let (mut h, form) = pinned(AreaRect { x: 0, y: 0, w: 300, h: 300 }, true);
        press(&mut h, form, 1);
        assert!(h.ui.is_open(form), "um clique só não fecha");
        press(&mut h, form, 1);
        assert!(!h.ui.is_open(form));
    }

    /// Um print da galeria nasce no meio, reduzido se não couber; o tamanho tem limites.
    #[test]
    fn lugar_e_limites() {
        let work = AreaRect { x: 1920, y: 0, w: 1000, h: 800 };
        assert_eq!(centered(200, 100, work), (2320, 350, 1.0));
        let (x, y, s) = centered(4000, 1000, work);
        assert_eq!((x, y), (2020, 300));
        assert!((s - 0.2).abs() < 0.001);
        assert_eq!(clamped(0.01, 100, 64), 0.5, "o lado menor fica com 32 px");
        assert_eq!(clamped(0.5, 20, 400), 1.0, "menor que isso: o tamanho real");
        assert_eq!(clamped(99.0, 100, 100), SCALE_MAX);
    }
}
