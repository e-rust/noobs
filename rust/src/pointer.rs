//! Os ponteiros do mouse que o editor do print põe na imagem ([`crate::print_editor`], a
//! ferramenta Ponteiro): os do Windows, desenhados em vetor como no Windows (brancos com o
//! contorno preto; o de ocupado, azul), em qualquer tamanho e girados.
//!
//! Com "Meus cursores do Windows" ([`Pointer::own`]), o desenho é o cursor do esquema do
//! usuário (o `system_cursor_image` do Aylis), lido uma vez por print; sem ele, o vetor daqui.
//!
//! Cada ponteiro é desenhado numa grade de 32 unidades (o tamanho do cursor do Windows a
//! 100%), com o ponto quente (onde o clique do ponteiro cai) na origem: o ponteiro fica com o
//! ponto quente onde o usuário clicou, e gira em volta dele.

use std::cell::RefCell;

use aylis::core::CursorShape;
use aylis::prelude::{Brush, Canvas, Color, Image, LineCap, LineJoin, Path, PointF, RectF, Stroke, Ui};

/// O tamanho pedido ao sistema, em px: o cursor de 32 px quatro vezes maior (fica nítido
/// aumentado no print).
const OWN_SIZE: u32 = 128;

/// Os ponteiros do Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorKind {
    #[default]
    Arrow,
    Hand,
    IBeam,
    Cross,
    Wait,
    AppStarting,
    Help,
    No,
    SizeAll,
    SizeNS,
    SizeWE,
    SizeNWSE,
    SizeNESW,
    Pen,
}

/// Todos, na ordem do seletor.
pub const KINDS: [CursorKind; 14] = [
    CursorKind::Arrow,
    CursorKind::Hand,
    CursorKind::IBeam,
    CursorKind::Cross,
    CursorKind::Wait,
    CursorKind::AppStarting,
    CursorKind::Help,
    CursorKind::No,
    CursorKind::SizeAll,
    CursorKind::SizeNS,
    CursorKind::SizeWE,
    CursorKind::SizeNWSE,
    CursorKind::SizeNESW,
    CursorKind::Pen,
];

/// O tamanho inicial e os limites da roda do mouse, em px (o do Windows a 100% é 32).
pub const SIZE_DEFAULT: f32 = 32.0;
pub const SIZE_MIN: f32 = 16.0;
pub const SIZE_MAX: f32 = 160.0;
pub const SIZE_STEP: f32 = 4.0;
/// O giro de cada dente da roda com o Shift, em graus.
pub const ANGLE_STEP: f32 = 15.0;

/// A grade do desenho (o ponteiro com `size` igual a ela fica em 1:1).
const GRID: f32 = 32.0;
/// A espessura do contorno, em unidades da grade.
const OUTLINE: f32 = 1.4;
const WHITE: Color = Color::rgba(255, 255, 255, 255);
const BLACK: Color = Color::rgba(0, 0, 0, 255);
/// O azul do ponteiro de ocupado (a trilha clara e o arco escuro que gira).
const BUSY_TRACK: Color = Color::rgba(0x8C, 0xCB, 0xF7, 255);
const BUSY_ARC: Color = Color::rgba(0x00, 0x67, 0xC0, 255);

impl CursorKind {
    /// O nome guardado nas preferências.
    pub fn key(self) -> &'static str {
        match self {
            CursorKind::Arrow => "arrow",
            CursorKind::Hand => "hand",
            CursorKind::IBeam => "ibeam",
            CursorKind::Cross => "cross",
            CursorKind::Wait => "wait",
            CursorKind::AppStarting => "appstarting",
            CursorKind::Help => "help",
            CursorKind::No => "no",
            CursorKind::SizeAll => "sizeall",
            CursorKind::SizeNS => "sizens",
            CursorKind::SizeWE => "sizewe",
            CursorKind::SizeNWSE => "sizenwse",
            CursorKind::SizeNESW => "sizenesw",
            CursorKind::Pen => "pen",
        }
    }

    pub fn from_key(k: &str) -> Option<CursorKind> {
        KINDS.iter().copied().find(|c| c.key() == k)
    }

    /// A forma do cursor do sistema (o `system_cursor_image` do Aylis).
    fn shape(self) -> CursorShape {
        match self {
            CursorKind::Arrow => CursorShape::Default,
            CursorKind::Hand => CursorShape::Pointer,
            CursorKind::IBeam => CursorShape::Text,
            CursorKind::Cross => CursorShape::Crosshair,
            CursorKind::Wait => CursorShape::Wait,
            CursorKind::AppStarting => CursorShape::Progress,
            CursorKind::Help => CursorShape::Help,
            CursorKind::No => CursorShape::NotAllowed,
            CursorKind::SizeAll => CursorShape::Move,
            CursorKind::SizeNS => CursorShape::ResizeVertical,
            CursorKind::SizeWE => CursorShape::ResizeHorizontal,
            CursorKind::SizeNWSE => CursorShape::ResizeNwSe,
            CursorKind::SizeNESW => CursorShape::ResizeNeSw,
            CursorKind::Pen => CursorShape::Pen,
        }
    }

    fn index(self) -> usize {
        KINDS.iter().position(|k| *k == self).unwrap_or(0)
    }

    /// Onde fica o desenho em volta do ponto quente, em unidades da grade (sem girar).
    fn extent(self) -> RectF {
        match self {
            CursorKind::Arrow => RectF::new(-1.0, -1.0, 14.0, 21.5),
            CursorKind::Help => RectF::new(-1.0, -1.0, 23.0, 21.5),
            CursorKind::AppStarting => RectF::new(-1.0, -1.0, 24.5, 26.0),
            CursorKind::Hand => RectF::new(-7.0, -1.0, 18.5, 23.0),
            CursorKind::Pen => RectF::new(-2.0, -17.0, 19.0, 19.0),
            CursorKind::IBeam => RectF::new(-5.0, -11.0, 10.0, 22.0),
            _ => RectF::new(-12.0, -12.0, 24.0, 24.0),
        }
    }
}

/// Um ponteiro na imagem: o ponto quente em (`x`, `y`) px físicos, `size` px (o tamanho do
/// cursor, como no Windows) e girado `angle` graus no sentido horário em volta do ponto quente.
/// `own`: o cursor do esquema do Windows do usuário, não o desenho padrão.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    pub kind: CursorKind,
    pub size: f32,
    pub angle: f32,
    pub own: bool,
}

/// Um cursor do usuário pronto para desenhar: a imagem, o ponto quente, o pedaço com pixels
/// (em volta do ponto quente, em px da imagem) e quantos px da imagem valem o cursor de 32.
struct Own {
    image: Image,
    hot: (f32, f32),
    content: RectF,
    nominal: f32,
}

thread_local! {
    /// Os cursores do usuário lidos (um por tipo; `Some(None)`: não deu para ler).
    static OWN: RefCell<Vec<Option<Option<std::rc::Rc<Own>>>>> = RefCell::new(vec![None; KINDS.len()]);
}

/// Relê os cursores do esquema do usuário pelo Aylis (a cada print, o esquema pode ter mudado).
pub fn reload_own(ui: &Ui) {
    let read: Vec<Option<Option<std::rc::Rc<Own>>>> = KINDS.iter().map(|k| Some(read_own(ui, *k))).collect();
    OWN.with(|o| *o.borrow_mut() = read);
}

/// O cursor do sistema de `kind`, pronto para desenhar. `None`: não deu para ler.
fn read_own(ui: &Ui, kind: CursorKind) -> Option<std::rc::Rc<Own>> {
    let c = ui.system_cursor_image(kind.shape(), OWN_SIZE);
    if c.width == 0 || c.height == 0 || !c.rgba.chunks_exact(4).any(|p| p[3] != 0) {
        crate::log::log(format!("Print: o cursor {:?} do sistema nao foi lido; vai o desenho padrao.", kind));
        return None;
    }
    // O pedaço com pixels (o resto da imagem do cursor é transparente).
    let (w, h) = (c.width as usize, c.height as usize);
    let hot = (c.hot_x as f32, c.hot_y as f32);
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if c.rgba[(y * w + x) * 4 + 3] != 0 {
                (l, t, r, b) = (l.min(x), t.min(y), r.max(x + 1), b.max(y + 1));
            }
        }
    }
    let content = if r > l { RectF::new(l as f32 - hot.0, t as f32 - hot.1, (r - l) as f32, (b - t) as f32) } else { RectF::new(0.0, 0.0, 1.0, 1.0) };
    // Pedido no tamanho `OWN_SIZE`: ele corresponde ao cursor de 32 px; o que veio menor, ao
    // tamanho que veio.
    let nominal = if c.width >= OWN_SIZE { OWN_SIZE as f32 } else { c.width as f32 };
    Some(std::rc::Rc::new(Own { image: Image::rgba(c.width, c.height, c.rgba), hot, content, nominal }))
}

/// O cursor do usuário para `kind` (o lido no [`reload_own`] do print aberto).
fn own(kind: CursorKind) -> Option<std::rc::Rc<Own>> {
    OWN.with(|o| o.borrow()[kind.index()].clone()).flatten()
}

impl Pointer {
    /// Onde o ponteiro desenha (para repintar): o círculo em volta do ponto quente que cabe o
    /// desenho em qualquer giro, com o contorno e a folga do antialiasing.
    pub fn bounds(&self) -> RectF {
        // O cursor do usuário: o pedaço com pixels, na escala dele.
        if let Some(o) = self.own.then(|| own(self.kind)).flatten() {
            let c = o.content;
            let far = [(c.x, c.y), (c.right(), c.y), (c.x, c.bottom()), (c.right(), c.bottom())]
                .iter()
                .map(|&(x, y): &(f32, f32)| (x * x + y * y).sqrt())
                .fold(0.0f32, f32::max);
            let r = far * self.size / o.nominal + 3.0;
            return RectF::new(self.x - r, self.y - r, r * 2.0, r * 2.0);
        }
        let e = self.kind.extent();
        let far = [(e.x, e.y), (e.right(), e.y), (e.x, e.bottom()), (e.right(), e.bottom())]
            .iter()
            .map(|&(x, y): &(f32, f32)| (x * x + y * y).sqrt())
            .fold(0.0f32, f32::max);
        let r = (far + OUTLINE * 2.0) * self.size / GRID + 2.0;
        RectF::new(self.x - r, self.y - r, r * 2.0, r * 2.0)
    }
}

/// O ângulo de volta a (-180, 180], em passos inteiros (o giro da roda soma sem acumular erro).
pub fn normalize_angle(a: f32) -> f32 {
    let a = a.rem_euclid(360.0);
    if a > 180.0 {
        a - 360.0
    } else {
        a
    }
}

fn pts(points: &[(f32, f32)]) -> Vec<PointF> {
    points.iter().map(|&(x, y)| PointF::new(x, y)).collect()
}

fn polygon(points: &[(f32, f32)]) -> Path {
    let mut p = Path::new();
    p.polygon(&pts(points), true);
    p
}

fn pen(c: Color, w: f32) -> Stroke {
    let mut s = Stroke::new(c, w);
    s.cap = LineCap::Round;
    s.join = LineJoin::Round;
    s
}

/// Branco com o contorno preto (o jeito dos ponteiros do Windows).
fn light(canvas: &mut dyn Canvas, path: &Path) {
    canvas.stroke_path(path, &pen(BLACK, OUTLINE * 2.0));
    canvas.fill_path(path, &Brush::Solid(WHITE));
}

/// Preto com o contorno branco (a barra de texto e a mira).
fn dark(canvas: &mut dyn Canvas, path: &Path) {
    canvas.stroke_path(path, &pen(WHITE, OUTLINE * 2.0));
    canvas.fill_path(path, &Brush::Solid(BLACK));
}

/// Um traço grosso em `fill` com o contorno em `edge` (o "?" e o sinal de proibido).
fn line(canvas: &mut dyn Canvas, path: &Path, width: f32, fill: Color, edge: Color) {
    canvas.stroke_path(path, &pen(edge, width + OUTLINE * 2.0));
    canvas.stroke_path(path, &pen(fill, width));
}

/// A seta do Windows, com a ponta (o ponto quente) na origem.
fn arrow_path() -> Path {
    polygon(&[(0.0, 0.0), (0.0, 17.0), (4.0, 13.2), (6.8, 19.5), (9.6, 18.3), (6.9, 12.2), (12.0, 12.2)])
}

/// A seta dupla vertical, centrada na origem; `deg` a gira (90: horizontal; 45 e -45: as
/// diagonais).
fn double_arrow(deg: f32) -> Path {
    let (l, h, w, s) = (10.5, 4.6, 4.2, 1.1);
    let raw = [(0.0, -l), (w, -l + h), (s, -l + h), (s, l - h), (w, l - h), (0.0, l), (-w, l - h), (-s, l - h), (-s, -l + h), (-w, -l + h)];
    let (sin, cos) = deg.to_radians().sin_cos();
    let rot: Vec<(f32, f32)> = raw.iter().map(|&(x, y)| (x * cos - y * sin, x * sin + y * cos)).collect();
    polygon(&rot)
}

/// As quatro setas do mover, centradas na origem: o contorno do braço de cima (do lado
/// esquerdo da ponta até a quina com o braço da direita), repetido girando 90° de cada vez.
fn four_arrows() -> Path {
    let (l, h, w, s) = (10.5, 4.6, 3.8, 1.1);
    let arm = [(-s, -l + h), (-w, -l + h), (0.0, -l), (w, -l + h), (s, -l + h), (s, -s)];
    let mut full = Vec::new();
    for q in 0..4 {
        for (x, y) in arm {
            full.push(match q {
                0 => (x, y),
                1 => (-y, x),
                2 => (-x, -y),
                _ => (y, -x),
            });
        }
    }
    polygon(&full)
}

/// O anel do ocupado em volta de `c`: a trilha clara e o arco escuro, com o contorno branco.
fn busy_ring(canvas: &mut dyn Canvas, c: PointF, r: f32, width: f32) {
    let mut ring = Path::new();
    ring.arc(c, r, r, 0.0, 360.0).close();
    canvas.stroke_path(&ring, &pen(WHITE, width + OUTLINE * 2.0));
    canvas.stroke_path(&ring, &pen(BUSY_TRACK, width));
    let mut arc = Path::new();
    arc.arc(c, r, r, -90.0, 110.0);
    canvas.stroke_path(&arc, &pen(BUSY_ARC, width));
}

/// Desenha `p` em `canvas` (coordenadas do form).
pub fn draw(canvas: &mut dyn Canvas, p: &Pointer) {
    canvas.save();
    canvas.translate(p.x, p.y);
    if p.angle != 0.0 {
        canvas.rotate(p.angle);
    }
    match p.own.then(|| own(p.kind)).flatten() {
        Some(o) => {
            let k = p.size / o.nominal;
            canvas.scale(k, k);
            draw_own(canvas, &o);
        }
        None => {
            let k = p.size / GRID;
            canvas.scale(k, k);
            draw_unit(canvas, p.kind);
        }
    }
    canvas.restore();
}

/// A imagem do cursor do usuário com o ponto quente na origem (px da imagem).
fn draw_own(canvas: &mut dyn Canvas, o: &Own) {
    let (w, h) = (o.image.known_size().map_or(0.0, |s| s.width), o.image.known_size().map_or(0.0, |s| s.height));
    canvas.draw_image(&o.image, RectF::new(0.0, 0.0, w, h), RectF::new(-o.hot.0, -o.hot.1, w, h), 1.0);
}

/// Desenha o ponteiro `kind` sem girar, centrado e do maior tamanho que cabe em `r` (os
/// botões do seletor).
pub fn draw_in(canvas: &mut dyn Canvas, kind: CursorKind, own_cursor: bool, r: RectF) {
    let o = own_cursor.then(|| own(kind)).flatten();
    let e = o.as_ref().map_or_else(|| kind.extent(), |o| o.content);
    // O do usuário não passa do tamanho dele dobrado (um cursor fino não vira um borrão).
    let mut k = (r.width / e.width).min(r.height / e.height);
    if let Some(o) = &o {
        k = k.min(64.0 / o.nominal);
    }
    let c = r.center();
    canvas.save();
    canvas.translate(c.x - (e.x + e.width / 2.0) * k, c.y - (e.y + e.height / 2.0) * k);
    canvas.scale(k, k);
    match &o {
        Some(o) => draw_own(canvas, o),
        None => draw_unit(canvas, kind),
    }
    canvas.restore();
}

/// O desenho na grade, com o ponto quente na origem.
fn draw_unit(canvas: &mut dyn Canvas, kind: CursorKind) {
    match kind {
        CursorKind::Arrow => light(canvas, &arrow_path()),
        CursorKind::AppStarting => {
            light(canvas, &arrow_path());
            busy_ring(canvas, PointF::new(16.5, 18.5), 4.2, 2.6);
        }
        CursorKind::Help => {
            light(canvas, &arrow_path());
            // O "?" à direita da seta: o gancho e o pingo, pretos com o contorno branco.
            let mut hook = Path::new();
            hook.move_to(13.6, 5.6);
            hook.cubic_to(13.6, 3.6, 15.0, 2.6, 16.8, 2.6);
            hook.cubic_to(18.8, 2.6, 20.0, 3.9, 20.0, 5.6);
            hook.cubic_to(20.0, 7.6, 17.0, 8.2, 17.0, 10.6);
            line(canvas, &hook, 2.2, BLACK, WHITE);
            let mut dot = Path::new();
            dot.move_to(17.0, 14.0).line_to(17.0, 14.01);
            line(canvas, &dot, 2.6, BLACK, WHITE);
        }
        CursorKind::Hand => {
            // A mão apontando: o indicador em pé (o ponto quente na ponta dele) e os outros
            // dedos dobrados, à direita.
            let mut hand = Path::new();
            hand.move_to(-1.6, 1.6);
            hand.cubic_to(-1.6, -0.5, 1.6, -0.5, 1.6, 1.6);
            hand.line_to(1.6, 8.2);
            hand.cubic_to(1.6, 6.6, 4.6, 6.6, 4.6, 8.2);
            hand.line_to(4.6, 9.0);
            hand.cubic_to(4.6, 7.4, 7.6, 7.4, 7.6, 9.0);
            hand.line_to(7.6, 9.8);
            hand.cubic_to(7.6, 8.2, 10.6, 8.2, 10.6, 9.8);
            hand.line_to(10.6, 15.0);
            hand.cubic_to(10.6, 18.0, 9.4, 19.4, 8.4, 21.0);
            hand.line_to(0.6, 21.0);
            hand.cubic_to(-1.0, 19.0, -2.4, 17.2, -4.0, 15.4);
            hand.line_to(-5.4, 13.6);
            hand.cubic_to(-6.4, 12.2, -4.8, 10.6, -3.4, 11.6);
            hand.line_to(-1.6, 13.0);
            hand.close();
            light(canvas, &hand);
            // As divisas dos dedos dobrados.
            let mut lines = Path::new();
            lines.move_to(1.6, 9.0).line_to(1.6, 12.6);
            lines.move_to(4.6, 9.4).line_to(4.6, 12.6);
            lines.move_to(7.6, 10.2).line_to(7.6, 12.6);
            canvas.stroke_path(&lines, &pen(BLACK, 1.0));
        }
        CursorKind::IBeam => dark(
            canvas,
            &polygon(&[
                (-3.6, -9.6),
                (-1.4, -9.6),
                (0.0, -8.6),
                (1.4, -9.6),
                (3.6, -9.6),
                (3.6, -8.4),
                (2.0, -8.4),
                (0.6, -7.5),
                (0.6, 7.5),
                (2.0, 8.4),
                (3.6, 8.4),
                (3.6, 9.6),
                (1.4, 9.6),
                (0.0, 8.6),
                (-1.4, 9.6),
                (-3.6, 9.6),
                (-3.6, 8.4),
                (-2.0, 8.4),
                (-0.6, 7.5),
                (-0.6, -7.5),
                (-2.0, -8.4),
                (-3.6, -8.4),
            ]),
        ),
        CursorKind::Cross => {
            let (l, s) = (10.5, 0.6);
            dark(
                canvas,
                &polygon(&[(-s, -l), (s, -l), (s, -s), (l, -s), (l, s), (s, s), (s, l), (-s, l), (-s, s), (-l, s), (-l, -s), (-s, -s)]),
            );
        }
        CursorKind::Wait => busy_ring(canvas, PointF::new(0.0, 0.0), 8.0, 4.0),
        CursorKind::No => {
            let r = 7.6;
            let mut ring = Path::new();
            ring.arc(PointF::new(0.0, 0.0), r, r, 0.0, 360.0).close();
            let (d, w) = (r * std::f32::consts::FRAC_1_SQRT_2, 2.6);
            let mut slash = Path::new();
            slash.move_to(-d, -d).line_to(d, d);
            // Os dois contornos primeiro: o branco por cima deles fica sem emenda.
            let edge = pen(BLACK, w + OUTLINE * 2.0);
            canvas.stroke_path(&ring, &edge);
            canvas.stroke_path(&slash, &edge);
            canvas.stroke_path(&ring, &pen(WHITE, w));
            canvas.stroke_path(&slash, &pen(WHITE, w));
        }
        CursorKind::SizeAll => light(canvas, &four_arrows()),
        CursorKind::SizeNS => light(canvas, &double_arrow(0.0)),
        CursorKind::SizeWE => light(canvas, &double_arrow(90.0)),
        CursorKind::SizeNWSE => light(canvas, &double_arrow(-45.0)),
        CursorKind::SizeNESW => light(canvas, &double_arrow(45.0)),
        CursorKind::Pen => {
            // A caneta inclinada, com a ponta (o ponto quente) embaixo à esquerda.
            let (sin, cos) = (-45f32).to_radians().sin_cos();
            let rot = |(x, y): (f32, f32)| (x * cos - y * sin, x * sin + y * cos);
            let body: Vec<(f32, f32)> = [(0.0, 0.0), (5.0, -2.3), (19.0, -2.3), (21.0, -1.2), (21.0, 1.2), (19.0, 2.3), (5.0, 2.3)].into_iter().map(rot).collect();
            light(canvas, &polygon(&body));
            let mut lines = Path::new();
            let (a, b) = (rot((5.0, -2.3)), rot((5.0, 2.3)));
            lines.move_to(a.0, a.1).line_to(b.0, b.1);
            let (a, b) = (rot((16.0, -2.3)), rot((16.0, 2.3)));
            lines.move_to(a.0, a.1).line_to(b.0, b.1);
            canvas.stroke_path(&lines, &pen(BLACK, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_das_preferencias_vao_e_voltam() {
        for k in KINDS {
            assert_eq!(CursorKind::from_key(k.key()), Some(k));
        }
        assert_eq!(CursorKind::from_key("x"), None);
    }

    #[test]
    fn angulo_volta_para_meia_volta() {
        assert_eq!(normalize_angle(195.0), -165.0);
        assert_eq!(normalize_angle(-180.0), 180.0);
        assert_eq!(normalize_angle(-15.0), -15.0);
        assert_eq!(normalize_angle(360.0), 0.0);
    }

    /// O retângulo de repintar cresce com o tamanho e cobre o desenho em qualquer giro.
    #[test]
    fn limites_crescem_com_o_tamanho() {
        let p = Pointer { x: 100.0, y: 100.0, kind: CursorKind::Arrow, size: 32.0, angle: 0.0, own: false };
        let b = p.bounds();
        assert!(b.x <= 100.0 - 21.0 && b.right() >= 100.0 + 21.0 && b.bottom() >= 121.0, "{b:?}");
        let g = Pointer { size: 64.0, ..p }.bounds();
        assert!(g.width > b.width * 1.8);
        // O do usuário: o ponto quente dentro e o tamanho na escala dele.
        let o = Pointer { own: true, ..p }.bounds();
        assert!(o.contains(PointF::new(100.0, 100.0)) && o.width > 20.0 && o.width < 200.0, "{o:?}");
    }
}
