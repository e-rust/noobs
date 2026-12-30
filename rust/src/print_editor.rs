//! O editor do print (Print Screen → escolher a área → anotar → copiar ou salvar), no form
//! `frmPrint` do Aylis: sem borda, sempre na frente, fora da barra de tarefas, cobrindo a
//! área de trabalho virtual inteira (todos os monitores) com 1 unidade = 1 pixel físico.
//!
//! * `imgShot`: a tela congelada no instante do atalho (o print), nítida;
//! * `imgShotEdit`: o print já salvo, ao editar um da galeria ([`start_edit`]): aí o form fica
//!   dentro da janela do NoOBS, como o visualizador, e não por cima da tela;
//! * `pnlShotStage`: por cima dela, o escurecido fora da área, a borda tracejada, as alças, o
//!   rótulo do tamanho, as marcas (setas, linhas, retângulos, lápis, marca-texto e ponteiros do
//!   mouse) e a dica do botão sob o mouse; recebe o mouse (escolher a área, mexer nela,
//!   desenhar);
//! * `lyShotTexts`: os textos, cada um um `Memo` só texto (`plain`) que cresce com o que se
//!   digita (`auto_size`), recortados na área escolhida (a camada anda com ela). O Memo traz
//!   o cursor, a seleção, os atalhos (setas, Home, End, Ctrl+A/C/X/V/Z...) e o menu de texto.
//!   Terminado, o mouse nele é do palco: arrastar o move e o clique volta a editar; digitando,
//!   ele se move pela moldura tracejada;
//! * `pnlShotBar`: a barra (Lápis, Linha, Seta, Retângulo, Marca-texto, Texto, Ponteiro | cor
//!   (com o Ponteiro, qual ponteiro), − tamanho + | Desfazer | Copiar, Salvar, Fechar) e o
//!   seletor de cores (ou de ponteiros), desenhados aqui.
//!
//! A imagem final é o pedaço do form na área escolhida (`Ui::render_rgba`), sem o escurecido,
//! a borda, as alças, a barra e o cursor dos textos: o mesmo desenho da tela.
//!
//! Sem área escolhida, com o Shift apertado, a área se encaixa na janela sob o mouse, ou na
//! parte dela (a página do navegador, uma lista...), e o clique a escolhe; a roda passa da parte
//! para a janela inteira e volta. Shift+arrastar junta numa área só as janelas (ou as partes)
//! dentro do retângulo do arrasto, como a seleção do Explorer (recolher tira o que ficou de
//! fora); a área de trabalho vazia não entra. Arrastar sem o Shift continua escolhendo uma área
//! livre. Com uma área já escolhida, passar o mouse com o Shift não mexe nela: o Shift+clique,
//! fora ou dentro dela, troca pela janela ou parte clicada (e o Shift+arrastar, pela junção).
//! As alças continuam puxando os lados.
//! Só vale o Shift apertado com o print aberto: o atalho que fecha o print na descida da tecla
//! (Ctrl+C, Shift+Enter) deixa o soltar dela para outra janela, e o modificador do evento do
//! mouse ficaria apertado no print seguinte.
//!
//! Teclado (o form vê antes, `key_preview`): Esc cancela (com o seletor aberto, fecha ele;
//! digitando, termina o texto); Enter salva (digitando, termina o texto; Shift+Enter, nova
//! linha); Ctrl+C copia (digitando, o trecho selecionado do texto; sem seleção, o print); Ctrl+P fixa o print na tela; Ctrl+Z desfaz a última marca; Ctrl+B, Ctrl+I e Ctrl+S trocam o
//! negrito, o itálico e o sublinhado do texto. A roda do mouse (ou − e +): a espessura, o
//! tamanho da fonte ou o do ponteiro; com o Ponteiro, o Shift+roda gira de 15 em 15°. A
//! ferramenta, a cor, os tamanhos, o estilo e o ponteiro (qual, tamanho e giro) ficam no config.

use std::cell::{Cell, RefCell};

use aylis::prelude::*;

use crate::annotate as an;
use crate::pointer::{self as pt, CursorKind};
use crate::engine::AreaRect;
use crate::generated::FrmPrint;
use crate::snap_windows::{self, SnapWindow};
use crate::{config, lang, log, mainthread};

/// Menor área aceita, em px físicos: arrastar menos que isso é clique perdido.
/// Não é o mínimo da seleção da gravação (32 px, do encoder): o print de um ícone ou de
/// uma linha de texto é pequeno de propósito.
const MIN_SIZE: f32 = 4.0;
/// O escurecido fora da área (0..255): o mesmo véu da seleção de área da gravação.
const DIM_ALPHA: u8 = 150;

/// O que fazer com o print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotAction {
    /// Salvar (o PNG na pasta de gravações e a área de transferência).
    Save,
    /// Salvar e abrir no visualizador do NoOBS.
    SaveOpen,
    /// Só a área de transferência, sem arquivo.
    Copy,
    /// Fixar na tela, por cima das outras janelas ([`crate::print_pin`]), sem arquivo.
    Pin,
}

/// O print pronto: a área (coordenadas da tela) e a imagem dela com as marcas (RGBA).
#[derive(Debug, Clone)]
pub struct ShotDone {
    pub action: ShotAction,
    pub area: AreaRect,
    pub rgba: Vec<u8>,
}

/// `None` = cancelado.
pub type OnShot = fn(Option<ShotDone>);

/// A ferramenta: o lápis e o marca-texto seguem o mouse; a linha, a seta e o retângulo vão
/// do ponto inicial ao final; clicar com o texto começa um texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tool {
    Pen,
    Line,
    #[default]
    Arrow,
    Rect,
    Marker,
    Text,
    /// Um ponteiro do mouse ([`crate::pointer`]): segue o mouse e o clique o põe.
    Pointer,
    /// Selecionar o texto do print (o do OCR) arrastando por cima, como numa página.
    Ocr,
}

/// As ferramentas, na ordem da barra.
const TOOLS: [Tool; 8] = [Tool::Pen, Tool::Line, Tool::Arrow, Tool::Rect, Tool::Marker, Tool::Text, Tool::Pointer, Tool::Ocr];

impl Tool {
    fn freehand(self) -> bool {
        matches!(self, Tool::Pen | Tool::Marker)
    }

    fn icon(self) -> &'static str {
        match self {
            Tool::Pen => "shot-pen",
            Tool::Line => "shot-line",
            Tool::Arrow => "shot-arrow",
            Tool::Rect => "shot-rect",
            Tool::Marker => "shot-marker",
            Tool::Text => "shot-text",
            Tool::Pointer => "shot-pointer",
            Tool::Ocr => "shot-select-text",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Tool::Pen => "pen",
            Tool::Line => "line",
            Tool::Arrow => "arrow",
            Tool::Rect => "rect",
            Tool::Marker => "marker",
            Tool::Text => "text",
            Tool::Pointer => "pointer",
            Tool::Ocr => "ocr",
        }
    }
}

/// Os ícones da barra (traço, grade 24).
const ICONS: [(&str, &str); 18] = [
    ("shot-pin", "M12 17v5 M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"),
    ("shot-select-text", "M5 3a2 2 0 0 0-2 2 M19 3a2 2 0 0 1 2 2 M21 19a2 2 0 0 1-2 2 M5 21a2 2 0 0 1-2-2 M9 3h1 M9 21h1 M14 3h1 M14 21h1 M3 9v1 M21 9v1 M3 14v1 M21 14v1 M7 8h10 M7 12h10 M7 16h6"),
    ("shot-save-copy", "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z M14 2v6h6 M12 12v6 M9 15h6"),
    ("shot-pen", "M21.17 6.81a2.82 2.82 0 0 0-3.99-3.99L3.84 16.17a2 2 0 0 0-.5.83l-1.32 4.35a.5.5 0 0 0 .62.62l4.35-1.32a2 2 0 0 0 .83-.5z"),
    ("shot-line", "M5 19L19 5"),
    ("shot-arrow", "M5 19L19 5 M9 5h10v10"),
    ("shot-rect", "M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"),
    ("shot-marker", "M9 11l-6 6v3h9l3-3 M22 12l-4.6 4.6a2 2 0 0 1-2.8 0l-5.2-5.2a2 2 0 0 1 0-2.8L14 4"),
    ("shot-text", "M4 7V4h16v3 M9 20h6 M12 4v16"),
    ("shot-pointer", "M5 3l5.5 17 2.6-7.2 7.2-2.6z"),
    ("shot-undo", "M9 14L4 9l5-5 M4 9h10.5a5.5 5.5 0 0 1 0 11H11"),
    ("shot-copy", "M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2"),
    ("shot-save", "M5 3h11l5 5v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M17 21v-8H7v8 M7 3v5h8"),
    ("shot-open", "M15 3h6v6 M10 14L21 3 M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"),
    ("shot-close", "M18 6L6 18 M6 6l12 12"),
    ("shot-minus", "M5 12h14"),
    ("shot-plus", "M5 12h14 M12 5v14"),
    ("shot-caret", "M6 9l6 6 6-6"),
];

/// Mexendo na área escolhida: movê-la inteira ou puxar uma alça (os lados que andam).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grab {
    Move,
    Edges { left: bool, top: bool, right: bool, bottom: bool },
}

/// A área `r` depois de arrastar `dx`, `dy` pegando em `g`: movida, presa dentro do form
/// (`w`×`h`); ou com os lados puxados, sem passar do lado oposto (fica com [`MIN_SIZE`]).
fn adjusted(r: RectF, g: Grab, dx: f32, dy: f32, w: f32, h: f32) -> RectF {
    match g {
        Grab::Move => {
            let x = (r.x + dx).clamp(0.0, (w - r.width).max(0.0));
            let y = (r.y + dy).clamp(0.0, (h - r.height).max(0.0));
            RectF::new(x, y, r.width, r.height)
        }
        Grab::Edges { left, top, right, bottom } => {
            let (mut l, mut t, mut rr, mut b) = (r.x, r.y, r.right(), r.bottom());
            if left {
                l = (r.x + dx).min(r.right() - MIN_SIZE).max(0.0);
            }
            if right {
                rr = (r.right() + dx).max(r.x + MIN_SIZE).min(w);
            }
            if top {
                t = (r.y + dy).min(r.bottom() - MIN_SIZE).max(0.0);
            }
            if bottom {
                b = (r.bottom() + dy).max(r.y + MIN_SIZE).min(h);
            }
            RectF::new(l, t, rr - l, b - t)
        }
    }
}

/// As 8 alças da área (cantos e meios dos lados): o centro e os lados que cada uma puxa.
fn handles(r: RectF) -> impl Iterator<Item = (PointF, Grab)> {
    let xs = [(r.x, true, false), ((r.x + r.right()) / 2.0, false, false), (r.right(), false, true)];
    let ys = [(r.y, true, false), ((r.y + r.bottom()) / 2.0, false, false), (r.bottom(), false, true)];
    ys.into_iter().flat_map(move |(y, top, bottom)| {
        xs.into_iter().filter_map(move |(x, left, right)| {
            (left || right || top || bottom).then_some((PointF::new(x, y), Grab::Edges { left, top, right, bottom }))
        })
    })
}

/// O cursor de quem puxa a alça `g`.
fn grab_cursor(g: Grab) -> &'static str {
    match g {
        Grab::Move => "move",
        Grab::Edges { left, top, right, bottom } => match (left || right, top || bottom) {
            (true, true) if (left && top) || (right && bottom) => "resize_nw_se",
            (true, true) => "resize_ne_sw",
            (true, false) => "resize_horizontal",
            _ => "resize_vertical",
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShotButton {
    Tool(Tool),
    /// Desfaz a última marca (como o Ctrl+Z).
    Undo,
    /// A cor atual: abre (ou fecha) o seletor de cores.
    ColorMenu,
    /// No seletor: uma cor de [`an::PALETTE`] (o índice)...
    Color(usize),
    /// ...ou a faixa de matizes (a cor sai do ponto clicado ou arrastado).
    Hue,
    /// ...e, embaixo, a barra da opacidade.
    Opacity,
    /// Com o Ponteiro, no lugar da cor: o ponteiro atual; abre (ou fecha) o seletor dos
    /// ponteiros...
    PointerMenu,
    /// ...e um deles ([`pt::KINDS`], o índice)...
    PointerKind(usize),
    /// ...e, embaixo deles, "Meus cursores do Windows" (liga e desliga).
    PointerOwn,
    /// − e + do tamanho (a espessura ou a fonte), e o número entre eles (só a dica).
    Smaller,
    Size,
    Bigger,
    Copy,
    /// Fixar o print na tela, por cima das outras janelas.
    Pin,
    /// Salvar e abrir no visualizador.
    SaveOpen,
    Save,
    Cancel,
}

/// A barra montada: onde ela fica, os botões (com os do seletor de cores, se aberto), os
/// separadores entre os grupos (x) e o quadro do seletor. Coordenadas do form.
#[derive(Debug, Clone, Default)]
struct Bar {
    rect: RectF,
    buttons: Vec<(ShotButton, RectF)>,
    seps: Vec<f32>,
    picker: Option<RectF>,
}

impl Bar {
    fn button(&self, b: ShotButton) -> Option<RectF> {
        self.buttons.iter().find(|(k, _)| *k == b).map(|(_, r)| *r)
    }

    /// O que ela ocupa (a barra e o seletor): o lugar do controle da barra.
    fn area(&self) -> RectF {
        self.picker.map_or(self.rect, |p| self.rect.union(p))
    }
}

/// Um print já salvo no editor: o tamanho da imagem (pixels), onde ela está no form e quantas
/// unidades do form tem cada pixel dela (menos quando ela é maior que a janela).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edit {
    w: i32,
    h: i32,
    rect: RectF,
    scale: f32,
}

impl Edit {
    /// A imagem `w`×`h` no meio de `room` (form), na escala `real` ou, se não couber, reduzida.
    fn fit(w: i32, h: i32, room: RectF, real: f32) -> Edit {
        let (fw, fh) = (w as f32, h as f32);
        let scale = (room.width / fw).min(room.height / fh).min(real);
        let (rw, rh) = (fw * scale, fh * scale);
        let rect = RectF::new((room.x + (room.width - rw) / 2.0).round(), (room.y + (room.height - rh) / 2.0).round(), rw, rh);
        Edit { w, h, rect, scale }
    }

    /// A área `sel` (form) em pixels inteiros da imagem.
    fn pixels(&self, sel: RectF) -> AreaRect {
        let span = |a: f32, b: f32, n: i32| {
            let start = ((a / self.scale).round() as i32).clamp(0, n - 1);
            (start, ((b / self.scale).round() as i32).clamp(start + 1, n) - start)
        };
        let (x, w) = span(sel.x - self.rect.x, sel.right() - self.rect.x, self.w);
        let (y, h) = span(sel.y - self.rect.y, sel.bottom() - self.rect.y, self.h);
        AreaRect { x, y, w, h }
    }

    /// Onde os pixels `a` da imagem estão no form.
    fn on_form(&self, a: AreaRect) -> RectF {
        let k = self.scale;
        RectF::new(self.rect.x + a.x as f32 * k, self.rect.y + a.y as f32 * k, a.w as f32 * k, a.h as f32 * k)
    }
}

/// Até onde a área vai: o form inteiro ou, editando um print salvo, a imagem dele.
fn limits(s: &State) -> RectF {
    s.edit.map_or(RectF::new(0.0, 0.0, s.size.0, s.size.1), |e| e.rect)
}

/// O ponto `p` preso na imagem do print sendo editado (no print da tela, como veio).
fn inside(s: &State, p: PointF) -> PointF {
    s.edit.map_or(p, |e| PointF::new(p.x.clamp(e.rect.x, e.rect.right()), p.y.clamp(e.rect.y, e.rect.bottom())))
}

/// O pedaço `tw`×`th` do canto da imagem `w`×`h`: o desenho arredonda o tamanho para cima e
/// pode vir com uma linha ou coluna a mais. `None`: a imagem não é desse tamanho.
fn trim(w: u32, h: u32, rgba: Vec<u8>, tw: i32, th: i32) -> Option<Vec<u8>> {
    let (w, h, tw, th) = (w as usize, h as usize, usize::try_from(tw).ok()?, usize::try_from(th).ok()?);
    if (w, h) == (tw, th) {
        return Some(rgba);
    }
    if !(tw..=tw + 1).contains(&w) || !(th..=th + 1).contains(&h) {
        return None;
    }
    Some(rgba.chunks_exact(w * 4).take(th).flat_map(|row| &row[..tw * 4]).copied().collect())
}

/// Um texto do print: o Memo e o que ele usa (a cor, o tamanho e o estilo).
#[derive(Debug, Clone, Copy, PartialEq)]
struct TextMark {
    memo: ComponentId,
    color: u32,
    size: f32,
    style: i32,
}

/// O que foi feito, em ordem: um desenho, um texto ou um texto levado para outro lugar (só para
/// o Desfazer: quanto o Memo andou).
#[derive(Debug, Clone, PartialEq)]
enum Item {
    Mark(an::Mark),
    Text(TextMark),
    Moved { memo: ComponentId, dx: f32, dy: f32 },
    /// Um texto que trocou de cor (só para o Desfazer: a cor de antes).
    Colored { memo: ComponentId, from: u32 },
}

/// O texto do clique com o botão direito: as cores abertas são dele.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Recolor {
    memo: ComponentId,
    /// A cor de antes.
    from: u32,
    /// Onde ele está (form): as cores abrem sem cobri-lo.
    rect: RectF,
}

/// Um texto pego com o mouse: soltar sem arrastar volta a editá-lo; arrastando, ele vai junto.
#[derive(Debug, Clone, Copy, PartialEq)]
struct TextGrab {
    memo: ComponentId,
    /// Onde o mouse apertou e onde o Memo estava (na camada dos textos).
    from: PointF,
    at: (f32, f32),
    moved: bool,
    /// Pego pela moldura enquanto era digitado: ao soltar, a digitação continua.
    typing: bool,
}

/// O texto do print ([`crate::ocr`]), lido numa thread quando o editor abre.
#[derive(Debug, Clone, Default, PartialEq)]
enum Ocr {
    #[default]
    Off,
    Reading,
    /// As palavras, em pixels da imagem (no print da tela, as mesmas unidades do form).
    Done(Vec<crate::ocr::Word>),
    /// Sem OCR: o motivo.
    Failed(String),
}

/// A leitura de agora: a resposta de uma anterior (de um print já fechado) não vale.
static OCR_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Default)]
struct State {
    ocr: Ocr,
    ocr_gen: u64,
    /// As palavras selecionadas com a ferramenta de texto (índices do [`Ocr::Done`], de um a
    /// outro na ordem de leitura) e a de onde o arrasto saiu.
    text_sel: Option<(usize, usize)>,
    text_anchor: Option<usize>,
    /// O aviso no lugar da dica do "Copiar texto" (copiado, nada para copiar) e quando
    /// apareceu.
    notice: Option<(String, std::time::Instant)>,
    /// O editor aberto (do atalho até fechar; o form nasce na fila da interface).
    open: bool,
    on_shot: Option<OnShot>,
    form: Option<ComponentId>,
    stage: Option<ComponentId>,
    texts: Option<ComponentId>,
    bar_id: Option<ComponentId>,
    /// Editando um print já salvo: onde a imagem dele está ([`start_edit`]) e quem a mostra.
    edit: Option<Edit>,
    image: Option<ComponentId>,
    /// O canto da área de trabalho virtual (form → tela) e o tamanho do form.
    origin: (i32, i32),
    size: (f32, f32),
    /// Pixels físicos por pixel lógico do sistema (os tamanhos da barra, das alças e do rótulo).
    k: f32,
    /// Onde o arrasto da área começou.
    anchor: Option<PointF>,
    /// A área (form) e a de antes de um clique fora dela (sem arrasto, ela volta).
    sel: Option<RectF>,
    prev_sel: Option<RectF>,
    /// A área está escolhida (a barra à vista).
    editing: bool,
    /// As janelas que estavam na tela no instante do print, e o encaixe nelas.
    windows: Vec<SnapWindow>,
    /// A área é a da janela sob o mouse (o Shift apertado), até o clique.
    snap: bool,
    /// Quantos passos da menor parte em direção à janela inteira (a roda).
    snap_up: usize,
    /// Este aperto do Shift já escolheu uma janela: não encaixa até soltar.
    snap_off: bool,
    /// O Shift+arrastar já juntou alguma vez neste arrasto (só para o log).
    gathering: bool,
    /// O Shift desceu com o print aberto (e não subiu).
    shift: bool,
    items: Vec<Item>,
    /// A seta, a linha ou o retângulo sendo arrastado (do ponto inicial ao atual).
    drawing: Option<an::Arrow>,
    /// O traço livre em andamento (lápis ou marca-texto).
    stroke: Option<an::Stroke>,
    /// Mexendo na área: o que, onde o mouse apertou e a área nesse instante.
    adjust: Option<(Grab, PointF, RectF)>,
    tool: Option<Tool>,
    /// A ferramenta que o atalho pediu para este print (`Some(None)`: nenhuma); `None` = a
    /// última usada. Vale só na abertura.
    start_tool: Option<Option<Tool>>,
    /// A ferramenta com que o editor abriu: sem trocar, a "última usada" do config fica.
    tool_at_open: Option<Tool>,
    /// A cor das próximas marcas (opaca) e a opacidade delas (%): a do marca-texto e a das
    /// outras ferramentas.
    color: u32,
    opacity: i32,
    marker_opacity: i32,
    width: f32,
    font_size: f32,
    text_style: i32,
    /// O Ponteiro: qual, o tamanho (px), o giro (graus) e onde a prévia está (o mouse).
    pointer_kind: CursorKind,
    pointer_size: f32,
    pointer_angle: f32,
    /// Os cursores do esquema do Windows do usuário, não o desenho padrão.
    pointer_own: bool,
    pointer_at: Option<PointF>,
    prefs: bool,
    /// O texto sendo digitado (o Memo com o foco).
    typing: Option<ComponentId>,
    /// A moldura do texto sendo digitado (form): arrastar por ela move o texto.
    text_box: Option<RectF>,
    /// O texto que acabou de perder o foco: o clique no palco tira o foco antes de chegar, e é
    /// por ele que se sabe que a moldura pega era a do texto em edição.
    left: Option<(ComponentId, RectF)>,
    text_grab: Option<TextGrab>,
    /// Onde a camada dos textos está (a área quando ela foi posta).
    texts_at: (f32, f32),
    bar: Option<Bar>,
    picker: bool,
    /// Onde o seletor abre: no ponto do clique com o botão direito; `None`, embaixo do botão
    /// da cor, na barra.
    picker_at: Option<PointF>,
    /// O texto que o seletor aberto está colorindo.
    recolor: Option<Recolor>,
    /// A ferramenta que o Esc soltou: continua sendo a "última usada" do próximo print.
    esc_tool: Option<Tool>,
    /// A faixa do seletor sendo arrastada ([`ShotButton::Hue`] ou [`ShotButton::Opacity`]).
    slide: Option<ShotButton>,
    hover: Option<ShotButton>,
    cursor: &'static str,
    /// Montando a imagem final: só o print e as marcas.
    exporting: bool,
    /// O Esc desceu no editor: o print cancela quando ele sobe. Fechando na descida, a subida
    /// ia para o app de trás, que recebia um Esc.
    esc_down: bool,
}

/// Os dois editores: o do print da tela e o da edição de um print salvo, que fica dentro da
/// janela do NoOBS. Cada um com o seu estado: dá para tirar um print com uma edição aberta.
const SHOT: usize = 0;
const EDIT: usize = 1;

thread_local! {
    static ST: [RefCell<State>; 2] = Default::default();
    /// De qual editor é o que está rodando agora ([`at`]).
    static WHICH: Cell<usize> = const { Cell::new(SHOT) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    ST.with(|s| f(&mut s[WHICH.get()].borrow_mut()))
}

/// Roda `f` no editor `which`.
fn at<R>(which: usize, f: impl FnOnce() -> R) -> R {
    let before = WHICH.replace(which);
    let out = f();
    WHICH.set(before);
    out
}

/// Liga um evento do editor de agora: o handler roda no estado dele.
fn on(ui: &mut Ui, id: ComponentId, event: &str, handler: impl Fn(&mut Ui, ComponentId, &EventArgs) + 'static) {
    let which = WHICH.get();
    ui.on(id, event, move |ui, sender, args| at(which, || handler(ui, sender, args)));
}

#[cfg(test)]
thread_local! {
    static TEST_SHOT: std::cell::Cell<Option<OnShot>> = const { std::cell::Cell::new(None) };
}

/// O editor do print da tela aberto agora? (A edição de um print salvo não conta.)
pub fn is_active() -> bool {
    #[cfg(test)]
    if TEST_SHOT.with(|p| p.get().is_some()) {
        return true;
    }
    at(SHOT, || with(|s| s.open))
}

/// Um print salvo sendo editado na janela do NoOBS?
pub fn is_editing() -> bool {
    at(EDIT, || with(|s| s.open))
}

/// O teclado da janela do NoOBS com uma edição aberta. `true`: a tecla era dela.
pub fn edit_key(ui: &mut Ui, k: &KeyEvent) -> bool {
    let open = is_editing();
    if open {
        at(EDIT, || key_down(ui, k));
    }
    open
}

/// Teste: termina o editor aberto pelo atalho como se o usuário tivesse cancelado.
#[cfg(test)]
pub fn test_cancel() -> bool {
    match TEST_SHOT.with(|p| p.take()) {
        Some(cb) => {
            cb(None);
            true
        }
        None => false,
    }
}

/// Abre o editor sobre `rgba` (`w`×`h`, a área de trabalho virtual inteira, tirada no
/// instante do atalho). `false`: já há um aberto, ou a imagem não é do tamanho da tela (um
/// monitor entrou ou saiu no meio). O form nasce na fila da interface. Com `preset` (a
/// área do último print, em coordenadas de tela), o editor já abre com ela escolhida.
pub fn start(on_shot: OnShot, rgba: Vec<u8>, w: i32, h: i32, preset: Option<AreaRect>, tool: &str) -> bool {
    if is_active() || crate::area_select::is_active() {
        return false;
    }
    let tool = start_tool_of(tool);
    #[cfg(test)]
    {
        crate::testkit::record_effect("area_select:print".to_string());
        let _ = (rgba, w, h, preset, tool);
        TEST_SHOT.with(|p| p.set(Some(on_shot)));
        return true;
    }
    #[allow(unreachable_code)]
    {
        let screen = crate::screenshot::virtual_screen();
        log!("Print: tela virtual {}x{} em ({}, {}).", screen.w, screen.h, screen.x, screen.y);
        if (w, h) != (screen.w, screen.h) || rgba.len() != w as usize * h as usize * 4 {
            log!("Print: a imagem {w}x{h} nao bate com a tela {}x{}.", screen.w, screen.h);
            return false;
        }
        let windows = snap_windows::list();
        with(|s| {
            s.open = true;
            s.on_shot = Some(on_shot);
            s.windows = windows;
            s.start_tool = tool;
        });
        crate::app_view::with_ui(move |ui| {
            let scale = ui.system_scale() as f32;
            log!("Print: escala do sistema {scale:.2}.");
            if let Err(e) = open(ui, rgba, w, h, (screen.x, screen.y), scale, preset) {
                log!("Print: o editor nao abriu ({e}).");
                cancel(ui);
            }
        });
        true
    }
}

/// Abre o editor num print já salvo (`rgba`, `w`×`h`), dentro da janela do NoOBS, com a
/// imagem inteira escolhida: as mesmas ferramentas, e a área vira o recorte. O resultado sai
/// no tamanho real da imagem, com a `area` em pixels dela. `false`: já há uma edição aberta.
pub fn start_edit(on_shot: OnShot, rgba: Vec<u8>, w: i32, h: i32) -> bool {
    if is_editing() || w <= 0 || h <= 0 || rgba.len() != w as usize * h as usize * 4 {
        return false;
    }
    #[cfg(test)]
    {
        crate::testkit::record_effect(format!("print_editor:edit:{w}x{h}"));
        TEST_SHOT.with(|p| p.set(Some(on_shot)));
        return true;
    }
    #[allow(unreachable_code)]
    {
        let Some(main) = crate::app_view::main_form() else { return false };
        at(EDIT, || with(|s| {
            s.open = true;
            s.on_shot = Some(on_shot);
        }));
        crate::app_view::with_ui(move |ui| at(EDIT, || {
            if let Err(e) = open_edit(ui, main, rgba, w, h) {
                log!("Print: a edicao nao abriu ({e}).");
                cancel(ui);
            }
        }));
        true
    }
}

/// Onde a imagem editada pode ficar na janela de `size`: sobra lugar para o rótulo do tamanho
/// em cima e a barra embaixo.
fn room(size: (f32, f32)) -> RectF {
    RectF::new(24.0, 40.0, (size.0 - 48.0).max(50.0), (size.1 - 104.0).max(50.0))
}

/// O maior zoom da edição: um pixel da imagem num pixel da tela.
fn real_scale(ui: &Ui) -> f32 {
    1.0 / crate::app_player::window_scale(ui)
}

/// O editor dentro do form `parent` (a janela do NoOBS), por cima de tudo, com o print salvo
/// inteiro escolhido.
fn open_edit(ui: &mut Ui, parent: ComponentId, rgba: Vec<u8>, w: i32, h: i32) -> Result<(), String> {
    register_icons(ui);
    let f = FrmPrint::create_in(ui, parent).map_err(|e| e.to_string())?;
    let form = f.form.id;
    f.form.set_align(ui, Align::Contents);
    crate::app_view::below_title(ui, form);
    f.form.set_visible(ui, true);
    f.imgShot.set_visible(ui, false);
    ui.layout();
    let size = ui.bounds(form).map_or((1280.0, 720.0), |b| (b.width, b.height));
    attach(ui, &f, (0, 0), size, 1.0);
    read_text(rgba.clone(), w, h);
    let edit = Edit::fit(w, h, room(size), real_scale(ui));
    if let Some(v) = ui.get_mut::<ImageView>(f.imgShotEdit.id) {
        v.set_picture(Some(aylis::prelude::Image::rgba(w as u32, h as u32, rgba)));
    }
    f.imgShotEdit.set_visible(ui, true);
    with(|s| {
        s.image = Some(f.imgShotEdit.id);
        s.edit = Some(edit);
        s.editing = true;
    });
    place_image(ui, edit);
    set_selection(ui, Some(edit.rect));
    refresh_bar(ui);
    damage_stage(ui);
    ui.set_focus(f.pnlShotStage.id);
    on(ui, f.pnlShotStage.id, "on_resize", |ui, _, _| refit(ui));
    log!("Print: editando um salvo de {w}x{h} (escala {:.3}).", edit.scale);
    Ok(())
}

fn place_image(ui: &mut Ui, edit: Edit) {
    if let Some(cb) = with(|s| s.image).and_then(|id| ui.control_mut(id)) {
        cb.set_rect(edit.rect.x, edit.rect.y, edit.rect.width, edit.rect.height);
    }
}

/// A janela mudou de tamanho: a imagem editada se ajusta, e a área, as marcas e os textos vão
/// junto.
fn refit(ui: &mut Ui) {
    let Some((form, old, before)) = with(|s| Some((s.form?, s.edit?, s.size))) else { return };
    let Some(size) = ui.bounds(form).map(|b| (b.width, b.height)).filter(|s| *s != before && s.0 > 0.0 && s.1 > 0.0) else { return };
    let new = Edit::fit(old.w, old.h, room(size), real_scale(ui));
    let f = new.scale / old.scale;
    let (dx, dy) = (new.rect.x - old.rect.x * f, new.rect.y - old.rect.y * f);
    let texts = with(|s| {
        s.size = size;
        s.edit = Some(new);
        // O arrasto em andamento acaba; refazendo a área, a de antes volta.
        s.drawing = None;
        s.stroke = None;
        s.adjust = None;
        s.text_grab = None;
        s.pointer_at = None;
        if s.anchor.take().is_some() {
            s.sel = s.prev_sel.take();
            s.editing = s.sel.is_some();
        }
        s.sel = s.sel.map(|r| RectF::new(r.x * f + dx, r.y * f + dy, r.width * f, r.height * f));
        s.texts_at = (s.texts_at.0 * f + dx, s.texts_at.1 * f + dy);
        let mut texts = Vec::new();
        for item in &mut s.items {
            match item {
                Item::Mark(m) => m.rescale(f, dx, dy),
                Item::Text(t) => {
                    t.size *= f;
                    texts.push(*t);
                }
                Item::Moved { dx, dy, .. } => {
                    *dx *= f;
                    *dy *= f;
                }
                Item::Colored { .. } => {}
            }
        }
        texts
    });
    place_image(ui, new);
    for t in texts {
        if let Some(cb) = ui.control_mut(t.memo) {
            let (x, y) = (cb.left() * f, cb.top() * f);
            cb.set_position(x, y);
        }
        style_memo(ui, &t);
    }
    place_texts(ui);
    damage_stage(ui);
    refresh_bar(ui);
}

fn register_icons(ui: &mut Ui) {
    for (name, d) in ICONS {
        let _ = ui.register_icon_svg(name, d, "", 24.0);
    }
}

/// O editor de agora passa a ser o form `f`: o estado do começo e os eventos.
fn attach(ui: &mut Ui, f: &crate::generated::FrmPrintComponents, origin: (i32, i32), size: (f32, f32), k: f32) {
    with(|s| {
        s.open = true;
        s.form = Some(f.form.id);
        s.stage = Some(f.pnlShotStage.id);
        s.texts = Some(f.lyShotTexts.id);
        s.bar_id = Some(f.pnlShotBar.id);
        s.origin = origin;
        s.size = size;
        s.k = k;
        reset(s);
    });
    // Os cursores do esquema do usuário, relidos a cada print (o esquema pode ter mudado).
    pt::reload_own(ui);
    wire(ui, f);
    let _ = ui.set_prop(f.pnlShotBar.id, "visible", false);
}

/// Monta o form do print, liga os eventos e mostra.
fn open(ui: &mut Ui, rgba: Vec<u8>, w: i32, h: i32, origin: (i32, i32), k: f32, preset: Option<AreaRect>) -> Result<ComponentId, String> {
    register_icons(ui);
    let form = FrmPrint::create(ui).map_err(|e| e.to_string())?;
    // Pelo id: com uma edição aberta na janela, há dois frmPrint.
    let f = FrmPrint::components_of(ui, form).ok_or("os componentes do frmPrint")?;
    let (fw, fh) = (w as f32, h as f32);
    if let Some(cb) = ui.control_mut(form) {
        cb.set_size(fw, fh);
    }
    let for_ocr = rgba.clone();
    if let Some(v) = ui.get_mut::<ImageView>(f.imgShot.id) {
        v.set_picture(Some(aylis::prelude::Image::rgba(w as u32, h as u32, rgba)));
    }
    attach(ui, &f, origin, (fw, fh), k);
    read_text(for_ocr, w, h);
    // Sem a animação do Windows ao abrir: o `wsShot` do form (`animation` desligado) vale ao
    // criar a janela, antes de ela aparecer; o editor aparece na hora sobre a tela congelada.
    // Sem dona: com o `show`, o Aylis faz a janela do print ser possuída pela do form aberto
    // antes (a principal, escondida na bandeja), e o Windows mostra, minimiza e ativa as duas
    // juntas; depois do print a principal aparecia branca (hibernada, sem pintar).
    ui.show_owned(form, None).map_err(|e| e.to_string())?;
    ui.set_focus(f.pnlShotStage.id);
    // A área do último print: já escolhida, com a barra e as alças (dá para ajustar, desenhar
    // ou salvar direto). Só se cabe inteira no form.
    let full = RectF::new(0.0, 0.0, w as f32, h as f32);
    let preset = preset.map(|a| RectF::new((a.x - origin.0) as f32, (a.y - origin.1) as f32, a.w as f32, a.h as f32)).filter(|r| full.contains_rect(*r) && r.width >= MIN_SIZE && r.height >= MIN_SIZE);
    if let Some(r) = preset {
        with(|s| s.editing = true);
        set_selection(ui, Some(r));
        refresh_bar(ui);
        damage_stage(ui);
        log!("Print: abrindo na ultima area {}x{} em ({}, {}).", r.width, r.height, r.x, r.y);
    }
    log!("Print: editor aberto ({w}x{h} em {}, {}).", origin.0, origin.1);
    Ok(form)
}

/// A ferramenta do atalho (uma de [`crate::hotkeys::SHOT_TOOLS`]): `None` = a última usada,
/// `Some(None)` = nenhuma (mover a área).
fn start_tool_of(key: &str) -> Option<Option<Tool>> {
    match key {
        "" => None,
        "none" => Some(None),
        key => TOOLS.into_iter().find(|t| t.key() == key).map(Some),
    }
}

/// Começo de um print: sem área nem marcas; a ferramenta, a cor e os tamanhos do último (os
/// do config: o outro editor pode ter mudado), ou a ferramenta que o atalho pediu.
fn reset(s: &mut State) {
    s.edit = None;
    s.anchor = None;
    s.sel = None;
    s.prev_sel = None;
    s.editing = false;
    s.snap = false;
    s.snap_up = 0;
    s.snap_off = false;
    s.gathering = false;
    s.shift = false;
    s.items.clear();
    s.drawing = None;
    s.stroke = None;
    s.adjust = None;
    s.typing = None;
    s.text_box = None;
    s.left = None;
    s.text_grab = None;
    s.texts_at = (0.0, 0.0);
    s.bar = None;
    s.picker = false;
    s.picker_at = None;
    s.recolor = None;
    s.esc_tool = None;
    s.slide = None;
    s.hover = None;
    s.cursor = "crosshair";
    s.exporting = false;
    s.esc_down = false;
    s.pointer_at = None;
    s.ocr = Ocr::Off;
    s.text_sel = None;
    s.text_anchor = None;
    s.notice = None;
    load_prefs(s);
    if let Some(tool) = s.start_tool.take() {
        s.tool = tool;
    }
    s.tool_at_open = s.tool;
}

/// As escolhas do editor (a ferramenta, a cor, a espessura, o tamanho e o estilo do texto)
/// ficam no config: valem para o próximo print, o próximo início e depois de reinstalar.
fn load_prefs(s: &mut State) {
    let num = |key: &str, default: f32, min: f32, max: f32| config::get_config_str(key, "").trim().parse::<f32>().map_or(default, |v| v.clamp(min, max));
    s.width = num("shotWidth", an::WIDTH_DEFAULT, an::WIDTH_MIN, an::WIDTH_MAX);
    s.font_size = num("shotFontSize", an::SIZE_DEFAULT, an::SIZE_MIN, an::SIZE_MAX);
    s.text_style = config::get_config_int("shotTextStyle", 0) & 7;
    s.pointer_kind = CursorKind::from_key(config::get_config_str("shotPointer", "").trim()).unwrap_or_default();
    s.pointer_size = num("shotPointerSize", pt::SIZE_DEFAULT, pt::SIZE_MIN, pt::SIZE_MAX);
    s.pointer_own = config::get_config_int("shotPointerOwn", 1) != 0;
    s.pointer_angle = pt::normalize_angle((num("shotPointerAngle", 0.0, -360.0, 360.0) / pt::ANGLE_STEP).round() * pt::ANGLE_STEP);
    s.color = u32::from_str_radix(config::get_config_str("shotColor", "").trim(), 16).unwrap_or(an::COLOR) | 0xFF00_0000;
    s.opacity = config::get_config_int("shotOpacity", an::OPACITY_DEFAULT).clamp(an::OPACITY_MIN, an::OPACITY_MAX);
    s.marker_opacity = config::get_config_int("shotMarkerOpacity", an::OPACITY_MARKER).clamp(an::OPACITY_MIN, an::OPACITY_MAX);
    s.tool = match config::get_config_str("shotTool", "").as_str() {
        "none" => None,
        key => Some(TOOLS.into_iter().find(|t| t.key() == key).unwrap_or(Tool::Arrow)),
    };
    s.prefs = true;
}

/// Grava as escolhas do editor (ao fechar o print). Só o que mudou vai para o disco.
fn save_prefs(s: &State) {
    if !s.prefs {
        return;
    }
    // A ferramenta só vira a "última usada" se foi trocada: a que o atalho escolheu, sem
    // trocar, não muda a dos outros atalhos.
    // Solta pelo Esc, a ferramenta continua a de antes.
    let kept = s.tool.or(s.esc_tool);
    let tool = kept.map_or("none", Tool::key);
    for (key, value) in [
        ("shotWidth", s.width.to_string()),
        ("shotFontSize", s.font_size.to_string()),
        ("shotColor", format!("{:08X}", s.color)),
        ("shotTool", tool.to_string()),
        ("shotPointer", s.pointer_kind.key().to_string()),
        ("shotPointerSize", s.pointer_size.to_string()),
        ("shotPointerAngle", s.pointer_angle.to_string()),
    ] {
        if key == "shotTool" && kept == s.tool_at_open {
            continue;
        }
        if config::get_config_str(key, "") != value {
            config::set_config_str(key, &value);
        }
    }
    if config::get_config_int("shotPointerOwn", 1) != i32::from(s.pointer_own) {
        config::set_config_int("shotPointerOwn", i32::from(s.pointer_own));
    }
    for (key, default, value) in [("shotOpacity", an::OPACITY_DEFAULT, s.opacity), ("shotMarkerOpacity", an::OPACITY_MARKER, s.marker_opacity)] {
        if config::get_config_int(key, default) != value {
            config::set_config_int(key, value);
        }
    }
    if config::get_config_int("shotTextStyle", 0) != s.text_style {
        config::set_config_int("shotTextStyle", s.text_style);
    }
}

// ---------------------------------------------------------------------------
// O texto do print (OCR)
// ---------------------------------------------------------------------------

/// Lê o texto de `rgba` (`w`×`h`) numa thread; as palavras chegam em [`ocr_done`].
fn read_text(rgba: Vec<u8>, w: i32, h: i32) {
    let generation = OCR_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    with(|s| {
        s.ocr = Ocr::Reading;
        s.ocr_gen = generation;
    });
    // Nos testes, quem dá as palavras é o teste ([`set_words`]).
    #[cfg(test)]
    {
        let _ = (rgba, w, h);
        return;
    }
    #[allow(unreachable_code)]
    {
        let which = WHICH.get();
        let spawned = std::thread::Builder::new().name("print-ocr".into()).spawn(move || {
            let t0 = std::time::Instant::now();
            let out = crate::ocr::recognize(&rgba, w as u32, h as u32);
            drop(rgba);
            let ms = t0.elapsed().as_millis();
            mainthread::queue(move || {
                crate::app_view::with_ui(move |ui| at(which, || ocr_done(ui, generation, out, ms)));
            });
        });
        if let Err(e) = spawned {
            with(|s| s.ocr = Ocr::Failed(e.to_string()));
        }
    }
}

/// O OCR terminou: as palavras (ou o motivo) ficam com o editor, se ainda é o mesmo print.
fn ocr_done(ui: &mut Ui, generation: u64, out: Result<(Vec<crate::ocr::Word>, String), String>, ms: u128) {
    if !with(|s| s.open && s.ocr_gen == generation) {
        return;
    }
    match out {
        Ok((words, lang)) => {
            log!("Print: OCR leu {} palavra(s) em {ms} ms (idioma {lang}).", words.len());
            set_words(ui, words);
        }
        Err(e) => {
            log!("Print: OCR indisponivel ({e}).");
            with(|s| s.ocr = Ocr::Failed(e));
            refresh_bar(ui);
        }
    }
}

/// As palavras do print (pixels da imagem).
fn set_words(ui: &mut Ui, words: Vec<crate::ocr::Word>) {
    with(|s| {
        s.ocr = Ocr::Done(words);
        s.text_sel = None;
        s.text_anchor = None;
    });
    damage_stage(ui);
    refresh_bar(ui);
}

/// A palavra no form: a imagem do print da tela é o form; a de um print salvo está em `edit`.
fn word_rect(s: &State, w: &crate::ocr::Word) -> RectF {
    match s.edit {
        Some(e) => RectF::new(e.rect.x + w.x * e.scale, e.rect.y + w.y * e.scale, w.w * e.scale, w.h * e.scale),
        None => RectF::new(w.x, w.y, w.w, w.h),
    }
}

/// As palavras lidas (vazio enquanto lê ou sem OCR).
fn words(s: &State) -> &[crate::ocr::Word] {
    match &s.ocr {
        Ocr::Done(w) => w,
        _ => &[],
    }
}

/// Os índices das palavras dentro da área (o meio delas).
fn words_in_area(s: &State) -> Vec<usize> {
    let Some(sel) = s.sel else { return Vec::new() };
    words(s).iter().enumerate().filter(|(_, w)| sel.contains(word_rect(s, w).center())).map(|(i, _)| i).collect()
}

/// A palavra da área sob `p` ou, fora de todas, a mais perto (a distância na vertical pesa
/// mais: o arrasto escorrega entre as linhas).
fn word_at(s: &State, p: PointF) -> Option<usize> {
    let all = words(s);
    words_in_area(s).into_iter().min_by(|&a, &b| {
        let d = |i: usize| {
            let r = word_rect(s, &all[i]);
            let dx = (r.x - p.x).max(p.x - r.right()).max(0.0);
            let dy = (r.y - p.y).max(p.y - r.bottom()).max(0.0);
            dx + 4.0 * dy
        };
        d(a).total_cmp(&d(b))
    })
}

/// As palavras selecionadas (só as da área).
fn selected_words(s: &State) -> Vec<usize> {
    let Some((a, b)) = s.text_sel else { return Vec::new() };
    words_in_area(s).into_iter().filter(|i| (a..=b).contains(i)).collect()
}

/// O texto a copiar: o selecionado ou, sem seleção, o da área inteira.
fn text_to_copy(s: &State) -> String {
    let mut ids = selected_words(s);
    if ids.is_empty() {
        ids = words_in_area(s);
    }
    let all = words(s);
    crate::ocr::text_of(ids.into_iter().map(|i| &all[i]))
}

/// Copia o texto e avisa na dica do botão. O texto todo da área fecha o editor, como o Copiar
/// da imagem; um trecho selecionado não (dá para copiar outro em seguida).
fn copy_text(ui: &mut Ui) {
    end_typing(ui);
    let (text, ocr, whole) = with(|s| (text_to_copy(s), s.ocr.clone(), selected_words(s).is_empty()));
    let notice = match ocr {
        Ocr::Reading => lang::tr("Ainda lendo o texto do print…"),
        Ocr::Failed(e) => lang::tr_with("Sem leitura de texto: {{why}}", &[("why", &e)]),
        Ocr::Off => return,
        Ocr::Done(_) if text.is_empty() => lang::tr("Nenhum texto na área"),
        Ocr::Done(_) => {
            aylis::core::clipboard::set_text(ui, &text);
            log!("Print: texto copiado ({} caractere(s)){}.", text.chars().count(), if whole { ", editor fechado" } else { "" });
            if whole {
                if let Some(cb) = close(ui) {
                    mainthread::queue(move || cb(None));
                }
                crate::app_view::show_toast(&lang::tr("Texto copiado"), &lang::tr("O texto do print está na área de transferência."), false, 0);
                return;
            }
            lang::tr("Texto copiado")
        }
    };
    with(|s| s.notice = Some((notice, std::time::Instant::now())));
    damage_stage(ui);
    refresh_bar(ui);
}

/// O aviso some depois de um tempo, no próximo movimento do mouse.
fn expire_notice(ui: &mut Ui) {
    if with(|s| s.notice.as_ref().is_some_and(|(_, t)| t.elapsed().as_millis() > 1500) && s.notice.take().is_some()) {
        damage_stage(ui);
    }
}

/// O arrasto da ferramenta de texto foi até `p`: seleciona da palavra de onde saiu até a de agora.
fn select_text_to(ui: &mut Ui, p: PointF) {
    let changed = with(|s| {
        let anchor = s.text_anchor?;
        let at = word_at(s, p)?;
        let new = Some((anchor.min(at), anchor.max(at)));
        (std::mem::replace(&mut s.text_sel, new) != new).then_some(())
    });
    if changed.is_some() {
        damage_stage(ui);
    }
}

// ---------------------------------------------------------------------------
// Fechar
// ---------------------------------------------------------------------------

/// Fecha o form (e solta o print, dezenas de MB) e devolve quem esperava o resultado.
fn close(ui: &mut Ui) -> Option<OnShot> {
    let (form, cb) = with(|s| {
        save_prefs(s);
        let out = (s.form.take(), s.on_shot.take());
        s.open = false;
        s.stage = None;
        s.texts = None;
        s.bar_id = None;
        s.typing = None;
        s.items.clear();
        s.windows.clear();
        s.bar = None;
        s.ocr = Ocr::Off;
        s.text_sel = None;
        s.text_anchor = None;
        s.notice = None;
        out
    });
    if WHICH.get() == EDIT {
        // A edição é um pedaço da janela do NoOBS: sai dela, e o teclado volta ao visualizador.
        if let Some(form) = form {
            ui.free(form);
            ui.invalidate();
        }
        crate::app_viewer::focus(ui);
    } else if let Some(form) = form {
        ui.close(form);
        // Sem trazer a janela principal para a frente: ao fechar um form, o Aylis pede para
        // ativar a dona dele ou o último form aberto (a principal, mesmo atrás de outras
        // janelas). Sem o pedido, o Windows devolve o foco à janela que estava na frente antes
        // do print.
        let _ = ui.take_activation();
    }
    cb
}

/// Cancelado (Esc, o botão direito, Fechar).
fn cancel(ui: &mut Ui) {
    log::log("Print: cancelado.");
    if let Some(cb) = close(ui) {
        mainthread::queue(move || cb(None));
    }
}

/// O print termina com `action`: a imagem é o pedaço do form na área (o print e as marcas,
/// sem a moldura, a barra e o cursor).
fn finish(ui: &mut Ui, action: ShotAction) {
    end_typing(ui);
    let (sel, origin, form, bar, n, edit) = with(|s| (s.sel, s.origin, s.form, s.bar_id, s.items.iter().filter(|i| !matches!(i, Item::Moved { .. } | Item::Colored { .. })).count(), s.edit));
    let (Some(sel), Some(form)) = (sel, form) else { return };
    with(|s| {
        s.exporting = true;
        s.hover = None;
    });
    if let Some(bar) = bar {
        let _ = ui.set_prop(bar, "visible", false);
    }
    ui.layout();
    // Um print salvo sai no tamanho real dele, mesmo reduzido na tela.
    let (sel, area, scale) = match edit {
        Some(e) => {
            let px = e.pixels(sel);
            (e.on_form(px), px, 1.0 / e.scale)
        }
        None => (sel, AreaRect { x: sel.x.round() as i32 + origin.0, y: sel.y.round() as i32 + origin.1, w: sel.width.round() as i32, h: sel.height.round() as i32 }, 1.0),
    };
    let image = ui.render_rgba(form, sel, scale);
    with(|s| s.exporting = false);
    let (w, h) = (area.w, area.h);
    let cb = close(ui);
    let Some(rgba) = image.and_then(|(iw, ih, rgba)| trim(iw, ih, rgba, w, h)) else {
        log!("Print: a imagem da area {}x{} nao saiu do desenho.", area.w, area.h);
        crate::app_view::show_toast(&lang::tr("Erro"), &lang::tr("Não foi possível capturar a tela."), true, 0);
        if let Some(cb) = cb {
            mainthread::queue(move || cb(None));
        }
        return;
    };
    log!("Print: {action:?} {w}x{h} em ({}, {}), {n} marca(s).", area.x, area.y);
    if let Some(cb) = cb {
        mainthread::queue(move || cb(Some(ShotDone { action, area, rgba })));
    }
}

// ---------------------------------------------------------------------------
// Medidas
// ---------------------------------------------------------------------------

pub(crate) fn sx(k: f32, v: f32) -> f32 {
    (v * k).round()
}

fn handle_px(k: f32) -> f32 {
    sx(k, 8.0)
}

/// A alça sob `p`: por dentro da área, o quadradinho à vista; por fora, com folga em volta. O
/// resto da borda não muda o tamanho: é da ferramenta, para desenhar até ela.
fn handle_at(r: RectF, p: PointF, k: f32) -> Option<Grab> {
    let reach = if r.contains(p) { handle_px(k) / 2.0 } else { sx(k, 7.0) };
    handles(r).find(|(c, _)| (p.x - c.x).abs() <= reach && (p.y - c.y).abs() <= reach).map(|(_, g)| g)
}

/// `p` rente à borda, pelo lado de fora, vai para dentro da área: a mira de quem começa a
/// desenhar bem na borda escapa por uns pixels.
fn onto_area(r: RectF, p: PointF, k: f32) -> PointF {
    let reach = sx(k, 7.0);
    let q = PointF::new(p.x.min(r.right() - 1.0).max(r.x), p.y.min(r.bottom() - 1.0).max(r.y));
    if (p.x - q.x).abs() <= reach && (p.y - q.y).abs() <= reach { q } else { p }
}

/// Altura de uma linha de texto do tamanho `size` (a da Segoe UI).
fn line_height(size: f32) -> f32 {
    size * 1.33
}

/// O rótulo "1280 × 720": o texto e a faixa dele, acima da área (ou abaixo, sem espaço).
pub(crate) fn label(sel: RectF, k: f32) -> (String, RectF) {
    let text = format!("{} × {}", sel.width.round(), sel.height.round());
    let (w, h, gap) = (text.chars().count() as f32 * sx(k, 7.0) + 2.0 * sx(k, 7.0), sx(k, 20.0), sx(k, 6.0));
    let y = if sel.y - h - gap >= 0.0 { sel.y - h - gap } else { sel.bottom() + gap };
    (text, RectF::new(sel.x, y, w, h))
}

/// O tamanho que a roda (e o − e o +) muda agora: o da fonte (digitando ou com o Texto)?
fn sizing_text(s: &State) -> bool {
    s.typing.is_some() || s.tool == Some(Tool::Text)
}

fn text_of(s: &State, memo: ComponentId) -> Option<&TextMark> {
    s.items.iter().find_map(|i| match i {
        Item::Text(t) if t.memo == memo => Some(t),
        _ => None,
    })
}

fn text_mut(s: &mut State, memo: ComponentId) -> Option<&mut TextMark> {
    s.items.iter_mut().find_map(|i| match i {
        Item::Text(t) if t.memo == memo => Some(t),
        _ => None,
    })
}

/// A cor marcada no seletor: a do texto que ele está colorindo ou a das próximas marcas.
fn picker_color(s: &State) -> u32 {
    s.recolor.and_then(|r| text_of(s, r.memo)).map_or(s.color, |t| t.color | 0xFF00_0000)
}

/// A opacidade (%) das próximas marcas da ferramenta de agora.
fn tool_opacity(s: &State) -> i32 {
    if s.tool == Some(Tool::Marker) {
        s.marker_opacity
    } else {
        s.opacity
    }
}

/// A opacidade marcada no seletor: a do texto que ele está colorindo ou a das próximas marcas.
fn picker_opacity(s: &State) -> i32 {
    s.recolor.and_then(|r| text_of(s, r.memo)).map_or_else(|| tool_opacity(s), |t| an::opacity_of(t.color))
}

/// Fechado o seletor, a troca de cor do texto vira um passo do Desfazer (se a cor mudou).
fn commit_recolor(s: &mut State) {
    let Some(r) = s.recolor.take() else { return };
    if text_of(s, r.memo).is_some_and(|t| t.color != r.from) {
        s.items.push(Item::Colored { memo: r.memo, from: r.from });
    }
}

/// A altura do nome e da porcentagem em cima da barra da opacidade.
const OPACITY_LABEL: f32 = 24.0;

/// O número entre o − e o +.
fn size_label(s: &State) -> String {
    let size = match s.typing.and_then(|m| text_of(s, m)) {
        Some(t) => t.size,
        None if s.tool == Some(Tool::Text) => s.font_size,
        None if s.tool == Some(Tool::Pointer) => s.pointer_size,
        None => s.width,
    };
    format!("{size:.0} px")
}

/// Monta a barra (com a área escolhida), colada embaixo da área (em cima, ou dentro, sem
/// espaço), alinhada à direita dela: [ferramentas] | [cor ▾  − 4 px +] | [Desfazer] |
/// [Copiar Fixar Salvar-e-abrir Salvar Fechar]. Com o seletor de cores aberto, ele vai embaixo da barra (ou em cima).
fn layout_bar(s: &State) -> Option<Bar> {
    let sel = s.sel.filter(|_| s.editing)?;
    let k = s.k;
    let (cw, ch) = s.size;
    let (h, gap, sep, margin) = (sx(k, 32.0), sx(k, 4.0), sx(k, 13.0), sx(k, 10.0));
    enum It {
        B(ShotButton, f32),
        Sep,
    }
    let pointer = s.tool == Some(Tool::Pointer);
    let mut items: Vec<It> = TOOLS.iter().map(|t| It::B(ShotButton::Tool(*t), h)).collect();
    items.extend([
        It::Sep,
        // O Ponteiro não tem cor (é o do Windows): no lugar dela, qual ponteiro.
        It::B(if pointer { ShotButton::PointerMenu } else { ShotButton::ColorMenu }, h + sx(k, 12.0)),
        It::B(ShotButton::Smaller, sx(k, 24.0)),
        // Largura fixa (a do maior número): a barra não muda de tamanho com a roda.
        It::B(ShotButton::Size, sx(k, 46.0)),
        It::B(ShotButton::Bigger, sx(k, 24.0)),
        It::Sep,
        It::B(ShotButton::Undo, h),
        It::Sep,
        It::B(ShotButton::Copy, h),
        It::B(ShotButton::Pin, h),
        It::B(ShotButton::SaveOpen, h),
        It::B(ShotButton::Save, h),
        It::B(ShotButton::Cancel, h),
    ]);
    let (mut x, mut rel, mut seps) = (gap, Vec::new(), Vec::new());
    for it in items {
        match it {
            It::B(b, w) => {
                rel.push((b, x, w));
                x += w + gap;
            }
            It::Sep => {
                seps.push(x + (sep - gap) / 2.0);
                x += sep;
            }
        }
    }
    let (bar_w, bar_h) = (x, h + 2.0 * gap);
    let bx = (sel.right() - bar_w).clamp(0.0, (cw - bar_w).max(0.0));
    let mut by = sel.bottom() + margin;
    if by + bar_h > ch {
        by = sel.y - margin - bar_h;
    }
    if by < 0.0 {
        by = sel.bottom() - bar_h - margin;
    }
    let rect = RectF::new(bx, by, bar_w, bar_h);
    let mut buttons: Vec<(ShotButton, RectF)> = rel.into_iter().map(|(b, x, w)| (b, RectF::new(bx + x, by + gap, w, h))).collect();
    let seps = seps.into_iter().map(|x| bx + x).collect();
    let mut picker = None;
    // O canto do seletor de `pw` × `ph`: no clique direito (dentro da janela e sem cobrir a
    // barra) ou embaixo do botão `anchor` (em cima, sem espaço).
    let place = |pw: f32, ph: f32, anchor: RectF, g: f32| -> (f32, f32) {
        let below = if rect.bottom() + g + ph <= ch { rect.bottom() + g } else { rect.y - g - ph };
        let Some(at) = s.picker_at else { return (anchor.x.clamp(0.0, (cw - pw).max(0.0)), below) };
        let (px, py) = (at.x.clamp(0.0, (cw - pw).max(0.0)), at.y.clamp(0.0, (ch - ph).max(0.0)));
        let free = |y: f32| y >= 0.0 && y + ph <= ch + 0.5 && !RectF::new(px, y, pw, ph).intersects(rect);
        // Cobriria a barra: abre para cima do clique (como um menu); sem espaço, junto da barra.
        // As cores de um texto abrem embaixo dele, ou em cima, para ele ficar à vista.
        let spots = s.recolor.map_or([py, at.y - ph], |t| [t.rect.bottom() + g, t.rect.y - g - ph]);
        let y = spots.into_iter().find(|&y| free(y)).unwrap_or(below);
        (px, y)
    };
    if s.picker && pointer && s.recolor.is_none() {
        // Os ponteiros, em duas linhas de sete, e embaixo "Meus cursores do Windows".
        let (sw, g, p, cols, own_h) = (sx(k, 32.0), sx(k, 4.0), sx(k, 8.0), 7usize, sx(k, 28.0));
        let rows = pt::KINDS.len().div_ceil(cols) as f32;
        let pw = 2.0 * p + cols as f32 * sw + (cols as f32 - 1.0) * g;
        let ph = 2.0 * p + rows * sw + (rows - 1.0) * g + g + own_h;
        let anchor = buttons.iter().find(|(b, _)| *b == ShotButton::PointerMenu).map_or(rect, |(_, r)| *r);
        let (px, py) = place(pw, ph, anchor, g);
        for i in 0..pt::KINDS.len() {
            let (row, col) = ((i / cols) as f32, (i % cols) as f32);
            buttons.push((ShotButton::PointerKind(i), RectF::new(px + p + col * (sw + g), py + p + row * (sw + g), sw, sw)));
        }
        buttons.push((ShotButton::PointerOwn, RectF::new(px + p, py + p + rows * (sw + g), pw - 2.0 * p, own_h)));
        picker = Some(RectF::new(px, py, pw, ph));
    } else if s.picker {
        // Duas linhas de seis cores, a faixa de matizes embaixo e a barra da opacidade, com o
        // nome e a porcentagem em cima dela.
        let (sw, g, p, hue_h, cols) = (sx(k, 22.0), sx(k, 6.0), sx(k, 8.0), sx(k, 18.0), 6usize);
        let pw = 2.0 * p + cols as f32 * sw + (cols as f32 - 1.0) * g;
        let rows = an::PALETTE.len().div_ceil(cols) as f32;
        let opacity_y = rows * (sw + g) + hue_h + sx(k, OPACITY_LABEL);
        let ph = 2.0 * p + opacity_y + hue_h;
        let anchor = buttons.iter().find(|(b, _)| *b == ShotButton::ColorMenu).map_or(rect, |(_, r)| *r);
        let (px, py) = place(pw, ph, anchor, g);
        for i in 0..an::PALETTE.len() {
            let (row, col) = ((i / cols) as f32, (i % cols) as f32);
            buttons.push((ShotButton::Color(i), RectF::new(px + p + col * (sw + g), py + p + row * (sw + g), sw, sw)));
        }
        buttons.push((ShotButton::Hue, RectF::new(px + p, py + p + rows * (sw + g), pw - 2.0 * p, hue_h)));
        buttons.push((ShotButton::Opacity, RectF::new(px + p, py + p + opacity_y, pw - 2.0 * p, hue_h)));
        picker = Some(RectF::new(px, py, pw, ph));
    }
    Some(Bar { rect, buttons, seps, picker })
}

/// O nome (e o atalho) do botão, na dica.
fn tip_key(s: &State, b: ShotButton) -> Option<&'static str> {
    Some(match b {
        // A ativa: clicar de novo a solta (e arrastar dentro passa a mover a área).
        ShotButton::Tool(t) if s.tool == Some(t) => "Clique de novo para mover a área",
        ShotButton::Tool(Tool::Pen) => "Lápis",
        ShotButton::Tool(Tool::Line) => "Linha",
        ShotButton::Tool(Tool::Arrow) => "Seta",
        ShotButton::Tool(Tool::Rect) => "Retângulo",
        ShotButton::Tool(Tool::Marker) => "Marca-texto",
        ShotButton::Tool(Tool::Text) => "Texto (arraste um já escrito para mover)",
        ShotButton::Tool(Tool::Pointer) => "Ponteiro do mouse",
        // O texto todo não tem botão: o Ctrl+Shift+C, que a dica conta.
        ShotButton::Tool(Tool::Ocr) => match s.ocr {
            Ocr::Failed(_) => "Sem leitura de texto neste Windows",
            _ => "Selecionar texto (Ctrl+Shift+C copia todo o texto)",
        },
        ShotButton::PointerMenu => "Qual ponteiro",
        ShotButton::Undo => "Desfazer (Ctrl+Z)",
        ShotButton::ColorMenu => "Cor",
        ShotButton::Smaller | ShotButton::Size | ShotButton::Bigger => {
            if sizing_text(s) {
                "Tamanho da fonte (roda do mouse)"
            } else if s.tool == Some(Tool::Pointer) {
                "Tamanho (roda do mouse); Shift+roda gira"
            } else {
                "Espessura (roda do mouse)"
            }
        }
        ShotButton::Cancel => "Cancelar (Esc)",
        ShotButton::Copy => "Copiar (Ctrl+C)",
        ShotButton::Pin => "Fixar na tela (Ctrl+P)",
        ShotButton::SaveOpen if s.edit.is_some() => "Salvar como cópia (Shift+Enter)",
        ShotButton::SaveOpen => "Salvar e abrir (Shift+Enter)",
        ShotButton::Save => "Salvar (Enter)",
        ShotButton::Color(_) | ShotButton::Hue | ShotButton::Opacity | ShotButton::PointerKind(_) | ShotButton::PointerOwn => return None,
    })
}

/// A dica do botão sob o mouse: o texto e a faixa, centrada nele, em cima da barra (ou
/// embaixo, sem espaço). Com o seletor aberto, nenhuma (ele fica no caminho).
fn layout_tip(s: &State) -> Option<(String, RectF)> {
    let bar = s.bar.as_ref()?;
    // O aviso da cópia do texto (copiado, nada na área...) vale mais que a dica; fica sobre o
    // botão de selecionar texto.
    let (b, text) = match &s.notice {
        Some((n, _)) => (ShotButton::Tool(Tool::Ocr), n.clone()),
        None => {
            let b = s.hover.filter(|_| !s.picker)?;
            (b, lang::tr(tip_key(s, b)?))
        }
    };
    let br = bar.button(b)?;
    let k = s.k;
    let (w, h, gap) = (text.chars().count() as f32 * sx(k, 7.0) + 2.0 * sx(k, 8.0), sx(k, 24.0), sx(k, 6.0));
    let x = (br.center().x - w / 2.0).clamp(0.0, (s.size.0 - w).max(0.0));
    let y = if bar.rect.y - gap - h >= 0.0 { bar.rect.y - gap - h } else { bar.rect.bottom() + gap };
    Some((text, RectF::new(x, y, w, h)))
}

/// A cor da faixa de matizes no x `x`.
fn hue_at(r: RectF, x: f32) -> u32 {
    let t = (x - r.x) / (r.width - 1.0).max(1.0);
    an::hsv(t.clamp(0.0, 1.0) * 360.0, 0.85, 0.95)
}

/// A opacidade (%) do ponto `x` da barra dela, no passo mais perto.
fn opacity_at(r: RectF, x: f32) -> i32 {
    let t = ((x - r.x) / (r.width - 1.0).max(1.0)).clamp(0.0, 1.0);
    let steps = (an::OPACITY_MAX - an::OPACITY_MIN) / an::OPACITY_STEP;
    an::OPACITY_MIN + (t * steps as f32).round() as i32 * an::OPACITY_STEP
}

/// Onde a opacidade `percent` está na barra dela (o contrário de [`opacity_at`]).
fn opacity_x(r: RectF, percent: i32) -> f32 {
    r.x + (percent - an::OPACITY_MIN) as f32 / (an::OPACITY_MAX - an::OPACITY_MIN) as f32 * (r.width - 1.0)
}

// ---------------------------------------------------------------------------
// Repintar
// ---------------------------------------------------------------------------

fn damage_stage(ui: &mut Ui) {
    if let Some(stage) = with(|s| s.stage) {
        ui.damage(stage);
    }
}

fn damage_stage_part(ui: &mut Ui, r: RectF) {
    if let Some(stage) = with(|s| s.stage) {
        ui.damage_part(stage, r);
    }
}

/// O que muda quando a área vai de `old` para `new`: as faixas das bordas das duas (o
/// contorno, as alças e o escurecido que entra ou sai) e os rótulos; o miolo comum fica.
pub(crate) fn selection_edges(old: Option<RectF>, new: Option<RectF>, k: f32) -> Vec<RectF> {
    let (a, b) = match (old, new) {
        (Some(a), Some(b)) => (a, b),
        (Some(r), None) | (None, Some(r)) => return vec![r.inflate(handle_px(k)), label(r, k).1.inflate(sx(k, 16.0))],
        (None, None) => return Vec::new(),
    };
    let step = (b.x - a.x).abs().max((b.y - a.y).abs()).max((b.right() - a.right()).abs()).max((b.bottom() - a.bottom()).abs());
    let band = handle_px(k) + 2.0 + step;
    let mut out = Vec::new();
    for r in [a, b] {
        let o = r.inflate(band);
        out.push(RectF::new(o.x, o.y, o.width, 2.0 * band));
        out.push(RectF::new(o.x, r.bottom() - band, o.width, 2.0 * band));
        out.push(RectF::new(o.x, o.y, 2.0 * band, o.height));
        out.push(RectF::new(r.right() - band, o.y, 2.0 * band, o.height));
        out.push(label(r, k).1.inflate(sx(k, 16.0)));
    }
    out
}

/// Troca a área: repinta só o que mudou e leva a camada dos textos junto.
fn set_selection(ui: &mut Ui, new: Option<RectF>) {
    let (old, k) = with(|s| (std::mem::replace(&mut s.sel, new), s.k));
    if old == new {
        return;
    }
    for r in selection_edges(old, new, k) {
        damage_stage_part(ui, r);
    }
    // As palavras lidas entram e saem inteiras (o meio delas), e vão além da faixa da borda.
    if with(|s| s.editing && s.tool == Some(Tool::Ocr) && !words(s).is_empty()) {
        for r in old.into_iter().chain(new) {
            damage_stage_part(ui, r);
        }
    }
    place_texts(ui);
}

/// A camada dos textos fica sobre a área (os textos recortados nela); os Memos andam ao
/// contrário para ficar parados na tela.
fn place_texts(ui: &mut Ui) {
    let (layer, sel, at, memos) = with(|s| {
        let memos: Vec<ComponentId> = s.items.iter().filter_map(|i| if let Item::Text(t) = i { Some(t.memo) } else { None }).collect();
        (s.texts, s.sel, s.texts_at, memos)
    });
    let (Some(layer), Some(sel)) = (layer, sel) else { return };
    let (dx, dy) = (sel.x - at.0, sel.y - at.1);
    if let Some(cb) = ui.control_mut(layer) {
        cb.set_rect(sel.x, sel.y, sel.width, sel.height);
    }
    let empty = memos.is_empty();
    if dx != 0.0 || dy != 0.0 {
        for m in memos {
            if let Some(cb) = ui.control_mut(m) {
                let (l, t) = (cb.left(), cb.top());
                cb.set_position(l - dx, t - dy);
            }
        }
    }
    with(|s| s.texts_at = (sel.x, sel.y));
    // Sem textos não há o que refazer: isto roda a cada movimento do mouse, e repintar a tela
    // inteira atrasava a seleção nas máquinas sem placa de vídeo (a issue 5). O texto novo
    // refaz o layout quando nasce, já com a camada no lugar.
    if !empty {
        ui.invalidate_form(layer);
    }
    update_text_box(ui);
}

/// Onde o Memo `memo` está no form.
fn memo_rect(ui: &Ui, memo: ComponentId) -> Option<RectF> {
    let at = with(|s| s.texts_at);
    ui.control(memo).map(|c| RectF::new(c.left() + at.0, c.top() + at.1, c.width(), c.height()))
}

/// A moldura do texto sendo digitado acompanha o Memo (ou some, sem texto em edição).
fn update_text_box(ui: &mut Ui) {
    let (typing, k) = with(|s| (s.typing, s.k));
    let new = typing.and_then(|m| memo_rect(ui, m)).map(|r| r.inflate(sx(k, 6.0)));
    let old = with(|s| std::mem::replace(&mut s.text_box, new));
    if old != new {
        for r in old.into_iter().chain(new) {
            damage_stage_part(ui, r.inflate(2.0));
        }
    }
}

/// O texto sob `p` (form), o de cima primeiro, dentro da área escolhida.
fn text_under(ui: &Ui, p: PointF) -> Option<ComponentId> {
    let memos: Vec<ComponentId> = with(|s| {
        if !s.editing || !s.sel.is_some_and(|r| r.contains(p)) {
            return Vec::new();
        }
        s.items.iter().rev().filter_map(|i| if let Item::Text(t) = i { Some(t.memo) } else { None }).collect()
    });
    memos.into_iter().find(|&m| memo_rect(ui, m).is_some_and(|r| r.contains(p)))
}

/// Leva o Memo para `x`, `y` (na camada dos textos).
fn put_text(ui: &mut Ui, memo: ComponentId, x: f32, y: f32) {
    if let Some(cb) = ui.control_mut(memo) {
        cb.set_position(x, y);
    }
    ui.invalidate_form(memo);
    update_text_box(ui);
}

/// Volta a digitar no texto `memo`, com o cursor no fim.
fn edit_text(ui: &mut Ui, memo: ComponentId) {
    if !ui.contains(memo) {
        return;
    }
    let end = memo_text(ui, memo).chars().count() as i64;
    ui.set_focus(memo);
    let _ = ui.set_prop(memo, "sel_start", end);
    let _ = ui.set_prop(memo, "sel_length", 0i64);
}

/// Remonta a barra e a dica pelo estado e repinta a tela do print inteira (o que mais mudou
/// junto: uma marca desfeita, a cor de um texto).
fn refresh_bar(ui: &mut Ui) {
    move_bar(ui);
    if with(|s| s.bar.is_some()) {
        ui.invalidate();
    }
}

/// Remonta a barra e a dica pelo estado e repinta só as duas: para o que roda a cada
/// movimento do mouse.
fn move_bar(ui: &mut Ui) {
    let (bar_id, old_tip, area) = with(|s| {
        let old_tip = layout_tip(s).map(|t| t.1);
        if !s.picker && s.slide.is_none() {
            commit_recolor(s);
        }
        s.bar = layout_bar(s);
        if s.bar.is_none() {
            s.picker = false;
            s.hover = None;
        }
        (s.bar_id, old_tip, s.bar.as_ref().map(Bar::area))
    });
    let Some(bar_id) = bar_id else { return };
    match area {
        Some(r) => {
            if let Some(cb) = ui.control_mut(bar_id) {
                cb.set_rect(r.x, r.y, r.width, r.height);
            }
            let _ = ui.set_prop(bar_id, "visible", true);
            ui.invalidate_form(bar_id);
        }
        None => {
            let _ = ui.set_prop(bar_id, "visible", false);
        }
    }
    ui.damage(bar_id);
    let new_tip = with(|s| layout_tip(s).map(|t| t.1));
    for r in old_tip.into_iter().chain(new_tip) {
        damage_stage_part(ui, r.inflate(2.0));
    }
}

fn set_hover(ui: &mut Ui, b: Option<ShotButton>) {
    if with(|s| std::mem::replace(&mut s.hover, b)) != b {
        // A dica de antes some: o retângulo dela é o do botão antigo.
        damage_stage(ui);
        refresh_bar(ui);
    }
}

fn set_cursor(ui: &mut Ui, cursor: &'static str) {
    let (stage, changed) = with(|s| (s.stage, std::mem::replace(&mut s.cursor, cursor) != cursor));
    if let (Some(stage), true) = (stage, changed) {
        let _ = ui.set_prop(stage, "cursor", cursor);
    }
}

// ---------------------------------------------------------------------------
// Desenho
// ---------------------------------------------------------------------------

const BAR_BG: u32 = 0xFF1C_1D1F;
const BAR_BORDER: u32 = 0xFF3A_3B3E;
const HOVER_BG: u32 = 0xFF34_3539;
const SEP: u32 = 0xFF45_4649;
const GREEN: u32 = 0xFF10_B981;
const GREEN_HOVER: u32 = 0xFF34_D399;
const GREEN_SOFT: u32 = 0xFF0F_3B2F;
const WHITE: u32 = 0xFFFF_FFFF;
const ICON: u32 = 0xFFE8_E8EA;

fn solid(c: u32) -> Brush {
    Brush::Solid(an::color(c))
}

pub(crate) fn text_style(size: f32, color: u32, align: TextAlign) -> TextStyle {
    TextStyle {
        font: FontSpec { family: "Segoe UI".into(), size, weight: FontWeight::SemiBold, ..Default::default() },
        color: an::color(color),
        h_align: align,
        v_align: TextAlign::Center,
        ..Default::default()
    }
}

/// O xadrez claro atrás de uma cor translúcida: três quadrados na altura de `r`.
fn checker(canvas: &mut dyn Canvas, r: RectF) {
    canvas.fill_rect(r, 0.0, &solid(WHITE));
    let side = r.height / 3.0;
    let cols = (r.width / side).ceil() as i32;
    for row in 0..3 {
        for col in (row % 2..cols).step_by(2) {
            let x = r.x + col as f32 * side;
            canvas.fill_rect(RectF::new(x, r.y + row as f32 * side, side.min(r.right() - x), side), 0.0, &solid(0xFFB4_B4B4));
        }
    }
}

/// Um retângulo arredondado com borda de 1 px.
pub(crate) fn round_box(canvas: &mut dyn Canvas, r: RectF, radius: f32, fill: u32, border: Option<u32>) {
    canvas.fill_rect(r, radius, &solid(fill));
    if let Some(b) = border {
        canvas.stroke_rect(r.inflate(-0.5), radius, &aylis::prelude::Stroke::new(an::color(b), 1.0));
    }
}

/// O palco: o escurecido fora da área, as marcas dentro dela, a borda, as alças, o rótulo
/// e a dica.
fn paint_stage(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
    ST.with(|st| {
        let Ok(s) = st[WHICH.get()].try_borrow() else { return };
        let full = RectF::new(0.0, 0.0, ctx.rect.width, ctx.rect.height);
        let dim = Brush::Solid(Color::rgba(0, 0, 0, DIM_ALPHA));
        let Some(r) = s.sel else {
            canvas.fill_rect(full, 0.0, &dim);
            return;
        };
        if !s.exporting {
            canvas.fill_rect(RectF::new(0.0, 0.0, full.width, r.y), 0.0, &dim);
            canvas.fill_rect(RectF::new(0.0, r.bottom(), full.width, full.height - r.bottom()), 0.0, &dim);
            canvas.fill_rect(RectF::new(0.0, r.y, r.x, r.height), 0.0, &dim);
            canvas.fill_rect(RectF::new(r.right(), r.y, full.width - r.right(), r.height), 0.0, &dim);
        }
        // As marcas só dentro da área (o que vai para o print).
        canvas.save();
        canvas.clip_rect(r);
        for item in &s.items {
            if let Item::Mark(m) = item {
                an::draw(canvas, m);
            }
        }
        if let Some(a) = s.drawing {
            an::draw(canvas, &drag_mark(a, s.tool));
        }
        if let Some(k) = &s.stroke {
            an::draw(canvas, &an::Mark::Stroke(k.clone()));
        }
        // Com a ferramenta de texto: as palavras lidas num contorno leve, e as selecionadas
        // em azul (nada disso vai para o print).
        if s.tool == Some(Tool::Ocr) && s.editing && !s.exporting {
            let all = words(&s);
            let chosen = selected_words(&s);
            let pad = sx(s.k, 2.0);
            for i in words_in_area(&s) {
                let r = word_rect(&s, &all[i]).inflate(pad);
                if chosen.contains(&i) {
                    canvas.fill_rect(r, sx(s.k, 2.0), &Brush::Solid(Color::rgba(0x33, 0x8C, 0xFF, 110)));
                } else {
                    canvas.stroke_rect(r.inflate(-0.5), sx(s.k, 2.0), &aylis::prelude::Stroke::new(Color::rgba(0x33, 0x8C, 0xFF, 120), 1.0));
                }
            }
        }
        // A prévia do Ponteiro, onde o mouse está (o clique a põe; não vai para o print).
        if let Some(p) = preview(&s).filter(|_| !s.exporting) {
            pt::draw(canvas, &p);
        }
        canvas.restore();
        if s.exporting {
            return;
        }
        let k = s.k;
        // A moldura do texto sendo digitado: arrastar por ela move o texto.
        if let Some(b) = s.text_box {
            // Traço e ponto, em verde: não se confunde com a borda da área.
            let (w, dash) = (sx(k, 1.0).max(1.0), sx(k, 2.0).max(2.0));
            let edge = b.inflate(-w / 2.0);
            canvas.stroke_rect(edge, sx(k, 3.0), &aylis::prelude::Stroke::new(Color::rgba(0x20, 0x20, 0x20, 200), w));
            canvas.stroke_rect(edge, sx(k, 3.0), &aylis::prelude::Stroke::new(Color::rgb(0x34, 0xD3, 0x99), w).dashed(vec![dash * 4.0, dash * 1.5, dash, dash * 1.5]));
        }
        // A borda tracejada por fora da área: um fio escuro com traços brancos.
        let edge = r.inflate(0.5);
        canvas.stroke_rect(edge, 0.0, &aylis::prelude::Stroke::new(Color::rgb(0x20, 0x20, 0x20), 1.0));
        let dash = sx(k, 4.0).max(2.0);
        canvas.stroke_rect(edge, 0.0, &aylis::prelude::Stroke::new(Color::WHITE, 1.0).dashed(vec![dash, dash]));
        // As alças (a área já escolhida): puxam os lados.
        if s.editing {
            let hp = handle_px(k);
            for (c, _) in handles(r) {
                let h = RectF::new(c.x - hp / 2.0, c.y - hp / 2.0, hp, hp);
                canvas.fill_rect(h, 0.0, &Brush::Solid(Color::rgb(0x20, 0x20, 0x20)));
                canvas.fill_rect(h.inflate(-1.0), 0.0, &Brush::Solid(Color::WHITE));
            }
        }
        // O tamanho, em px físicos (o do print).
        let (mut text, lr) = label(r, k);
        if let Some(px) = s.edit.map(|e| e.pixels(r)) {
            text = format!("{} × {}", px.w, px.h);
        }
        let style = text_style(sx(k, 12.0), 0xFFE6_E6E6, TextAlign::Center);
        let tw = canvas.measure_text(&text, &style).width;
        let lr = RectF::new(lr.x, lr.y, tw + 2.0 * sx(k, 7.0), lr.height);
        round_box(canvas, lr, sx(k, 5.0), 0xD914_1517, Some(0xFF2E_2F33));
        canvas.draw_text(&text, lr, &style);
        // A dica do botão sob o mouse.
        if let Some((text, tr)) = layout_tip(&s) {
            let style = text_style(sx(k, 13.0), WHITE, TextAlign::Center);
            let tw = canvas.measure_text(&text, &style).width;
            let tr = RectF::new(tr.center().x - (tw / 2.0 + sx(k, 8.0)), tr.y, tw + 2.0 * sx(k, 8.0), tr.height);
            let tr = RectF::new(tr.x.clamp(0.0, (full.width - tr.width).max(0.0)), tr.y, tr.width, tr.height);
            round_box(canvas, tr, sx(k, 7.0), 0xF012_1214, Some(BAR_BORDER));
            canvas.draw_text(&text, tr, &style);
        }
    });
}

/// A barra e o seletor de cores (o controle da barra cobre os dois).
fn paint_bar(canvas: &mut dyn Canvas, ctx: &PaintCtx<'_>) {
    ST.with(|st| {
        let Ok(s) = st[WHICH.get()].try_borrow() else { return };
        let Some(bar) = &s.bar else { return };
        let area = bar.area();
        let k = s.k;
        canvas.save();
        canvas.translate(-area.x, -area.y);
        let (radius, inner) = (sx(k, 10.0), sx(k, 7.0));
        round_box(canvas, bar.rect, radius, BAR_BG, Some(BAR_BORDER));
        if let Some(pr) = bar.picker {
            round_box(canvas, pr, radius, BAR_BG, Some(BAR_BORDER));
        }
        let inset = sx(k, 9.0);
        for x in &bar.seps {
            canvas.fill_rect(RectF::new(*x, bar.rect.y + inset, sx(k, 1.0).max(1.0), bar.rect.height - 2.0 * inset), 0.0, &solid(SEP));
        }
        let size = size_label(&s);
        for (b, r) in &bar.buttons {
            let hov = s.hover == Some(*b);
            let bg = match *b {
                ShotButton::Tool(t) if s.tool == Some(t) => Some(GREEN_SOFT),
                ShotButton::Save => Some(if hov { GREEN_HOVER } else { GREEN }),
                ShotButton::ColorMenu | ShotButton::PointerMenu if s.picker => Some(HOVER_BG),
                ShotButton::PointerKind(i) if pt::KINDS[i] == s.pointer_kind => Some(GREEN_SOFT),
                ShotButton::PointerOwn if hov => Some(HOVER_BG),
                ShotButton::Color(_) | ShotButton::Hue | ShotButton::Opacity | ShotButton::Size => None,
                _ if hov => Some(HOVER_BG),
                _ => None,
            };
            if let Some(bg) = bg {
                canvas.fill_rect(*r, inner, &solid(bg));
            }
            let icon = match *b {
                ShotButton::Tool(t) => Some((t.icon(), if s.tool == Some(t) { GREEN_HOVER } else { ICON })),
                ShotButton::Undo => Some(("shot-undo", ICON)),
                // Apagado enquanto lê o texto (ou sem OCR).
                ShotButton::Copy => Some(("shot-copy", ICON)),
                ShotButton::Pin => Some(("shot-pin", ICON)),
                ShotButton::SaveOpen => Some((if s.edit.is_some() { "shot-save-copy" } else { "shot-open" }, ICON)),
                ShotButton::Save => Some(("shot-save", WHITE)),
                ShotButton::Cancel => Some(("shot-close", ICON)),
                ShotButton::Smaller => Some(("shot-minus", ICON)),
                ShotButton::Bigger => Some(("shot-plus", ICON)),
                _ => None,
            };
            if let Some((name, c)) = icon {
                let side = sx(k, 18.0);
                let c0 = r.center();
                ctx.draw_icon(canvas, name, RectF::new(c0.x - side / 2.0, c0.y - side / 2.0, side, side), an::color(c));
            }
            match *b {
                ShotButton::ColorMenu => {
                    // A cor atual numa amostra, e o ▾ do seletor.
                    let m = sx(k, 8.0);
                    let side = r.height - 2.0 * m;
                    let sw = RectF::new(r.x + m, r.y + m, side, side);
                    canvas.fill_rect(sw.inflate(1.0), 0.0, &solid(0xFFA0_A0A0));
                    checker(canvas, sw);
                    canvas.fill_rect(sw, 0.0, &solid(an::with_opacity(s.color, tool_opacity(&s))));
                    let cs = sx(k, 12.0);
                    let cx = (sw.right() + r.right()) / 2.0;
                    ctx.draw_icon(canvas, "shot-caret", RectF::new(cx - cs / 2.0, r.center().y - cs / 2.0, cs, cs), an::color(0xFFDD_DDDD));
                }
                ShotButton::PointerMenu => {
                    // O ponteiro atual e o ▾ do seletor.
                    let m = sx(k, 6.0);
                    let side = r.height - 2.0 * m;
                    let sw = RectF::new(r.x + m, r.y + m, side, side);
                    pt::draw_in(canvas, s.pointer_kind, s.pointer_own, sw);
                    let cs = sx(k, 12.0);
                    let cx = (sw.right() + r.right()) / 2.0;
                    ctx.draw_icon(canvas, "shot-caret", RectF::new(cx - cs / 2.0, r.center().y - cs / 2.0, cs, cs), an::color(0xFFDD_DDDD));
                }
                ShotButton::PointerKind(i) => pt::draw_in(canvas, pt::KINDS[i], s.pointer_own, r.inflate(-sx(k, 5.0))),
                ShotButton::PointerOwn => {
                    // A caixinha (marcada: verde com o ✓) e o nome.
                    let side = sx(k, 14.0);
                    let bx = RectF::new(r.x + sx(k, 6.0), r.center().y - side / 2.0, side, side);
                    if s.pointer_own {
                        canvas.fill_rect(bx, sx(k, 3.0), &solid(GREEN));
                        let mut tick = Path::new();
                        tick.move_to(bx.x + side * 0.22, bx.y + side * 0.52).line_to(bx.x + side * 0.42, bx.y + side * 0.72).line_to(bx.x + side * 0.78, bx.y + side * 0.3);
                        canvas.stroke_path(&tick, &aylis::prelude::Stroke::new(Color::WHITE, sx(k, 2.0)));
                    } else {
                        canvas.stroke_rect(bx.inflate(-0.5), sx(k, 3.0), &aylis::prelude::Stroke::new(an::color(0xFFA0_A0A0), 1.0));
                    }
                    let tr = RectF::new(bx.right() + sx(k, 8.0), r.y, r.right() - bx.right() - sx(k, 8.0), r.height);
                    canvas.draw_text(&lang::tr("Meus cursores do Windows"), tr, &text_style(sx(k, 13.0), 0xFFDD_DDDD, TextAlign::Leading));
                }
                ShotButton::Size => canvas.draw_text(&size, *r, &text_style(sx(k, 13.0), 0xFFDD_DDDD, TextAlign::Center)),
                ShotButton::Color(i) => {
                    // A escolhida com moldura branca; as outras, um fio cinza.
                    let on = an::PALETTE[i] == picker_color(&s);
                    let ring = if on || hov { sx(k, 2.0) } else { 1.0 };
                    canvas.fill_rect(r.inflate(ring), 0.0, &solid(if on { WHITE } else if hov { 0xFFA0_A0A0 } else { 0xFF60_6060 }));
                    canvas.fill_rect(*r, 0.0, &solid(an::PALETTE[i]));
                }
                ShotButton::Hue => {
                    let stops = (0..=6).map(|i| GradientStop { offset: i as f32 / 6.0, color: an::color(an::hsv(i as f32 * 60.0, 0.85, 0.95)) }).collect();
                    canvas.fill_rect(r.inflate(1.0), 0.0, &solid(0xFF60_6060));
                    canvas.fill_rect(*r, 0.0, &Brush::Linear { start: PointF::new(r.x, r.y), end: PointF::new(r.right(), r.y), stops });
                }
                ShotButton::Opacity => {
                    let (c, percent) = (picker_color(&s), picker_opacity(&s));
                    let label_h = sx(k, OPACITY_LABEL);
                    let label = RectF::new(r.x, r.y - label_h, r.width, label_h);
                    canvas.draw_text(&lang::tr("Opacidade"), label, &text_style(sx(k, 12.0), 0xFFDD_DDDD, TextAlign::Leading));
                    canvas.draw_text(&format!("{percent}%"), label, &text_style(sx(k, 12.0), 0xFFDD_DDDD, TextAlign::Trailing));
                    // A cor, da mais transparente à opaca, sobre o xadrez.
                    let stops = [an::OPACITY_MIN, an::OPACITY_MAX].into_iter().enumerate().map(|(i, p)| GradientStop { offset: i as f32, color: an::color(an::with_opacity(c, p)) }).collect();
                    canvas.fill_rect(r.inflate(1.0), 0.0, &solid(if hov { 0xFFA0_A0A0 } else { 0xFF60_6060 }));
                    checker(canvas, *r);
                    canvas.fill_rect(*r, 0.0, &Brush::Linear { start: PointF::new(r.x, r.y), end: PointF::new(r.right(), r.y), stops });
                    // Onde está: um cursor branco com fio escuro, sem passar das pontas.
                    let w = sx(k, 4.0);
                    let x = (opacity_x(*r, percent) - w / 2.0).clamp(r.x, r.right() - w);
                    let thumb = RectF::new(x, r.y - sx(k, 2.0), w, r.height + sx(k, 4.0));
                    canvas.fill_rect(thumb.inflate(1.0), sx(k, 2.0), &solid(0xFF20_2020));
                    canvas.fill_rect(thumb, sx(k, 1.0), &solid(WHITE));
                }
                _ => {}
            }
        }
        canvas.restore();
    });
}

/// O ponteiro que o clique poria agora (a prévia sob o mouse), com o Ponteiro na área.
fn preview(s: &State) -> Option<pt::Pointer> {
    let at = s.pointer_at.filter(|_| s.editing && s.tool == Some(Tool::Pointer))?;
    Some(pt::Pointer { x: at.x, y: at.y, kind: s.pointer_kind, size: s.pointer_size, angle: s.pointer_angle, own: s.pointer_own })
}

/// A prévia do Ponteiro vai para `at` (`None`: some): repinta onde ela estava e onde fica.
fn move_preview(ui: &mut Ui, at: Option<PointF>) {
    let (old, new) = with(|s| {
        let old = preview(s).map(|p| p.bounds());
        s.pointer_at = at;
        (old, preview(s).map(|p| p.bounds()))
    });
    if old == new {
        return;
    }
    for r in old.into_iter().chain(new) {
        damage_stage_part(ui, r);
    }
}

/// O arrasto `a` como marca da ferramenta `tool`.
fn drag_mark(a: an::Arrow, tool: Option<Tool>) -> an::Mark {
    match tool {
        Some(Tool::Rect) => an::Mark::Rect(an::Frame::from_drag(&a)),
        Some(Tool::Line) => an::Mark::Line(a),
        _ => an::Mark::Arrow(a),
    }
}

// ---------------------------------------------------------------------------
// Textos (um Memo cada)
// ---------------------------------------------------------------------------

/// A cor, o tamanho e o estilo no Memo.
fn style_memo(ui: &mut Ui, t: &TextMark) {
    let m = t.memo;
    let _ = ui.set_prop(m, "font_family", "Segoe UI");
    let _ = ui.set_prop(m, "font_size", f64::from(t.size));
    let _ = ui.set_prop(m, "text_color", an::color(t.color).to_hex());
    let _ = ui.set_prop(m, "font_weight", if t.style & an::STYLE_BOLD != 0 { "bold" } else { "normal" });
    let _ = ui.set_prop(m, "font_italic", t.style & an::STYLE_ITALIC != 0);
    let _ = ui.set_prop(m, "font_underline", t.style & an::STYLE_UNDERLINE != 0);
}

/// Um texto novo em `p` (a linha centrada no clique), já com o foco.
fn new_text(ui: &mut Ui, p: PointF) {
    let (layer, at, color, size, style) = with(|s| (s.texts, s.texts_at, an::with_opacity(s.color, s.opacity), s.font_size, s.text_style));
    let Some(layer) = layer else { return };
    let memo = match ui.create("Memo", Some(layer)) {
        Ok(m) => m,
        Err(e) => {
            log!("Print: o texto nao nasceu ({e}).");
            return;
        }
    };
    for (prop, on) in [("plain", true), ("spellcheck", false), ("wrap", false), ("autocomplete", false), ("text_menu", false)] {
        let _ = ui.set_prop(memo, prop, on);
    }
    if let Some(cb) = ui.control_mut(memo) {
        cb.set_position(p.x - at.0, p.y - line_height(size) / 2.0 - at.1).set_auto_size(true);
    }
    let t = TextMark { memo, color, size, style };
    style_memo(ui, &t);
    wire_memo(ui, memo);
    with(|s| {
        s.items.push(Item::Text(t));
        s.typing = Some(memo);
    });
    ui.invalidate();
    ui.set_focus(memo);
    update_text_box(ui);
    refresh_bar(ui);
}

/// O texto de um Memo.
fn memo_text(ui: &Ui, memo: ComponentId) -> String {
    match ui.get_prop(memo, "text") {
        Ok(PropValue::String(s)) => s,
        _ => String::new(),
    }
}

/// O Memo ganhou o foco (clicado, ou recém-criado): é o texto em edição, e a cor, o tamanho
/// e o estilo dele passam a ser os da barra.
fn text_entered(ui: &mut Ui, memo: ComponentId) {
    let known = with(|s| {
        let Some(t) = text_of(s, memo).copied() else { return false };
        s.typing = Some(memo);
        s.tool = Some(Tool::Text);
        s.color = t.color | 0xFF00_0000;
        s.opacity = an::opacity_of(t.color);
        s.font_size = t.size;
        s.text_style = t.style;
        true
    });
    if known {
        // Digitando, o mouse é do Memo (o cursor, a seleção).
        let _ = ui.set_prop(memo, "hit_test", true);
        update_text_box(ui);
        refresh_bar(ui);
    }
}

/// Termina o texto `memo`: sem a seleção, e o mouse nele passa a ser do palco (clicar volta a
/// editar, arrastar move); vazio, ele sai.
fn finish_text(ui: &mut Ui, memo: ComponentId) {
    let _ = ui.set_prop(memo, "sel_length", 0i64);
    let _ = ui.set_prop(memo, "hit_test", false);
    // Só o texto lido e vazio sai: no meio de um evento do próprio Memo não dá para ler, e um
    // texto escrito não pode sumir por isso.
    let empty = matches!(ui.get_prop(memo, "text"), Ok(PropValue::String(t)) if t.trim().is_empty());
    with(|s| {
        if s.typing == Some(memo) {
            s.typing = None;
        }
        if empty {
            s.items.retain(|i| match i {
                Item::Text(t) => t.memo != memo,
                Item::Moved { memo: m, .. } | Item::Colored { memo: m, .. } => *m != memo,
                Item::Mark(_) => true,
            });
        }
    });
    update_text_box(ui);
    if empty && ui.contains(memo) {
        ui.free(memo);
        ui.invalidate();
    }
}

/// Termina o texto sendo digitado (o foco volta ao palco).
fn end_typing(ui: &mut Ui) {
    let (memo, stage) = with(|s| (s.typing, s.stage));
    if let Some(memo) = memo {
        finish_text(ui, memo);
    }
    if let Some(stage) = stage {
        ui.set_focus(stage);
    }
    refresh_bar(ui);
}

fn wire_memo(ui: &mut Ui, memo: ComponentId) {
    // A janela do NoOBS só vê a tecla depois do Memo: o Esc, o Enter e os estilos vêm antes.
    if WHICH.get() == EDIT {
        on(ui, memo, "on_key_down", |ui, _, args| {
            if let EventArgs::Key(k) = args {
                key_down(ui, k);
            }
        });
    }
    on(ui, memo, "on_enter", move |ui, _, _| text_entered(ui, memo));
    on(ui, memo, "on_exit", move |ui, _, _| {
        if with(|s| s.open && s.typing == Some(memo)) {
            with(|s| s.left = s.text_box.map(|b| (memo, b)));
            finish_text(ui, memo);
            refresh_bar(ui);
        }
    });
    // Digitando, o mouse é do Memo: o botão direito nele abre as cores, como no palco.
    on(ui, memo, "on_pointer_up", move |ui, _, args| {
        if let (EventArgs::Pointer(e), Some(r)) = (args, memo_rect(ui, memo)) {
            if e.button == PointerButton::Secondary {
                right_click(ui, PointF::new(r.x + e.position.x, r.y + e.position.y));
            }
        }
    });
    // O Memo cresce com o texto e com o tamanho da fonte: a moldura vai junto.
    on(ui, memo, "on_resize", |ui, _, _| update_text_box(ui));
    on(ui, memo, "on_wheel", |ui, _, args| {
        if let EventArgs::Wheel(e) = args {
            wheel_steps(ui, wheel_notches(e));
        }
    });
}

// ---------------------------------------------------------------------------
// Ações
// ---------------------------------------------------------------------------

/// A cor das próximas marcas, e a do texto sendo digitado, que continua. Com o seletor aberto
/// num texto já escrito, só a dele. A opacidade fica.
fn set_color(ui: &mut Ui, c: u32) {
    let text = with(|s| {
        let other = s.recolor.map(|r| r.memo).filter(|&m| s.typing != Some(m));
        if other.is_none() {
            s.color = c;
        }
        let m = other.or(s.typing)?;
        let t = text_mut(s, m)?;
        t.color = an::with_opacity(c, an::opacity_of(t.color));
        Some(*t)
    });
    if let Some(t) = text {
        style_memo(ui, &t);
    }
    refresh_bar(ui);
}

/// A opacidade (%) das próximas marcas (a do marca-texto é só dele) e a do texto sendo
/// digitado. Com o seletor aberto num texto já escrito, só a dele.
fn set_opacity(ui: &mut Ui, percent: i32) {
    let percent = percent.clamp(an::OPACITY_MIN, an::OPACITY_MAX);
    if with(|s| picker_opacity(s)) == percent {
        return;
    }
    let text = with(|s| {
        let other = s.recolor.map(|r| r.memo).filter(|&m| s.typing != Some(m));
        if other.is_none() {
            if s.tool == Some(Tool::Marker) {
                s.marker_opacity = percent;
            } else {
                s.opacity = percent;
            }
        }
        let m = other.or(s.typing)?;
        let t = text_mut(s, m)?;
        t.color = an::with_opacity(t.color, percent);
        Some(*t)
    });
    if let Some(t) = text {
        style_memo(ui, &t);
    }
    refresh_bar(ui);
}

/// O mouse em `x` (form) na faixa `b` do seletor: a matiz ou a opacidade dali.
fn slide_to(ui: &mut Ui, b: ShotButton, x: f32) {
    let Some(r) = with(|s| s.bar.as_ref().and_then(|bar| bar.button(b))) else { return };
    match b {
        ShotButton::Hue => set_color(ui, hue_at(r, x)),
        ShotButton::Opacity => set_opacity(ui, opacity_at(r, x)),
        _ => {}
    }
}

/// Ctrl+B, Ctrl+I e Ctrl+S: liga e desliga o negrito, o itálico e o sublinhado do texto em
/// edição e dos próximos.
fn toggle_text_style(ui: &mut Ui, bit: i32) {
    let text = with(|s| {
        s.text_style ^= bit;
        let style = s.text_style;
        let m = s.typing?;
        let t = text_mut(s, m)?;
        t.style = style;
        Some(*t)
    });
    if let Some(t) = text {
        style_memo(ui, &t);
    }
    refresh_bar(ui);
}

/// Desfaz a última marca (o texto em edição termina antes).
fn undo(ui: &mut Ui) {
    end_typing(ui);
    match with(|s| s.items.pop()) {
        Some(Item::Mark(m)) => damage_stage_part(ui, m.bounds()),
        Some(Item::Text(t)) => {
            if ui.contains(t.memo) {
                ui.free(t.memo);
                ui.invalidate();
            }
        }
        Some(Item::Moved { memo, dx, dy }) => {
            if let Some((x, y)) = ui.control(memo).map(|c| (c.left(), c.top())) {
                put_text(ui, memo, x - dx, y - dy);
            }
        }
        Some(Item::Colored { memo, from }) => {
            let text = with(|s| {
                let t = text_mut(s, memo)?;
                t.color = from;
                Some(*t)
            });
            if let Some(t) = text {
                style_memo(ui, &t);
            }
        }
        None => {}
    }
    refresh_bar(ui);
}

/// Os dentes da roda (o touchpad manda frações: conta 1).
fn wheel_notches(e: &WheelEvent) -> i32 {
    notches(e.delta.y)
}

fn notches(delta: f32) -> i32 {
    let d = delta / WHEEL_LINE;
    if d.abs() >= 1.0 {
        d.round() as i32
    } else if delta == 0.0 {
        0
    } else {
        delta.signum() as i32
    }
}

/// A roda no palco e na barra: com o Ponteiro, o Shift+roda gira o ponteiro (o Windows
/// manda o Shift+roda na vertical; um mouse com roda lateral, na horizontal); o resto,
/// [`wheel_steps`].
fn wheel(ui: &mut Ui, e: &WheelEvent) {
    if with(|s| s.snap) {
        snap_wheel(ui, wheel_notches(e));
        return;
    }
    // Sobre a barra da opacidade, a roda é dela.
    if with(|s| s.picker && s.hover == Some(ShotButton::Opacity)) {
        set_opacity(ui, with(|s| picker_opacity(s)) + wheel_notches(e) * an::OPACITY_STEP);
        return;
    }
    if e.modifiers.shift && with(|s| s.tool == Some(Tool::Pointer) && s.typing.is_none()) {
        let n = if e.delta.y != 0.0 { notches(e.delta.y) } else { notches(e.delta.x) };
        rotate_pointer(ui, n);
        return;
    }
    wheel_steps(ui, wheel_notches(e));
}

/// Gira o ponteiro [`pt::ANGLE_STEP`] graus por dente: a roda para baixo, no sentido horário.
fn rotate_pointer(ui: &mut Ui, steps: i32) {
    if steps == 0 {
        return;
    }
    let (old, new) = with(|s| {
        let old = preview(s).map(|p| p.bounds());
        s.pointer_angle = pt::normalize_angle(s.pointer_angle - steps as f32 * pt::ANGLE_STEP);
        (old, preview(s).map(|p| p.bounds()))
    });
    for r in old.into_iter().chain(new) {
        damage_stage_part(ui, r);
    }
}

/// A roda do mouse (e o − e o +): no texto sendo digitado (ou com a ferramenta Texto), o
/// tamanho da fonte, 2 px por dente; nas outras, a espessura, 1 px por dente (a marca sendo
/// arrastada acompanha).
fn wheel_steps(ui: &mut Ui, steps: i32) {
    if steps == 0 {
        return;
    }
    let text = with(|s| {
        if let Some(t) = s.typing.and_then(|m| text_mut(s, m)) {
            t.size = (t.size + steps as f32 * an::SIZE_STEP).clamp(an::SIZE_MIN, an::SIZE_MAX);
            let t = *t;
            s.font_size = t.size;
            Some(Some(t))
        } else if s.tool == Some(Tool::Text) && s.drawing.is_none() && s.stroke.is_none() {
            s.font_size = (s.font_size + steps as f32 * an::SIZE_STEP).clamp(an::SIZE_MIN, an::SIZE_MAX);
            Some(None)
        } else if s.tool == Some(Tool::Pointer) {
            s.pointer_size = (s.pointer_size + steps as f32 * pt::SIZE_STEP).clamp(pt::SIZE_MIN, pt::SIZE_MAX);
            Some(None)
        } else {
            None
        }
    });
    match text {
        Some(Some(t)) => style_memo(ui, &t),
        Some(None) => damage_stage(ui),
        None => {
            with(|s| {
                s.width = (s.width + steps as f32).clamp(an::WIDTH_MIN, an::WIDTH_MAX);
                let w = s.width;
                if let Some(d) = s.drawing.as_mut() {
                    d.width = w;
                }
                if let Some(k) = s.stroke.as_mut() {
                    k.width = w;
                }
            });
            damage_stage(ui);
        }
    }
    refresh_bar(ui);
}

fn run_button(ui: &mut Ui, b: ShotButton, p: PointF) {
    match b {
        ShotButton::Cancel => cancel(ui),
        ShotButton::Copy => finish(ui, ShotAction::Copy),
        ShotButton::Pin => finish(ui, ShotAction::Pin),
        ShotButton::SaveOpen => finish(ui, ShotAction::SaveOpen),
        ShotButton::Save => finish(ui, ShotAction::Save),
        ShotButton::Tool(t) => {
            // A ativa de novo: solta (sem ferramenta, arrastar dentro move a área).
            let next = with(|s| if s.tool == Some(t) { None } else { Some(t) });
            set_tool(ui, next);
            with(|s| s.esc_tool = None);
        }
        ShotButton::Undo => undo(ui),
        ShotButton::ColorMenu | ShotButton::PointerMenu => {
            with(|s| {
                s.picker = !s.picker;
                s.picker_at = None;
            });
            refresh_bar(ui);
        }
        ShotButton::PointerKind(i) => {
            with(|s| {
                s.picker = false;
                s.pointer_kind = pt::KINDS[i];
            });
            refresh_bar(ui);
        }
        // Troca o desenho e deixa o seletor aberto (para ver os ponteiros como ficam).
        ShotButton::PointerOwn => {
            with(|s| s.pointer_own = !s.pointer_own);
            damage_stage(ui);
            refresh_bar(ui);
        }
        ShotButton::Color(i) => {
            with(|s| s.picker = false);
            set_color(ui, an::PALETTE[i]);
        }
        // Arrastar na faixa escolhe a matiz (soltar fecha o seletor) ou a opacidade.
        ShotButton::Hue | ShotButton::Opacity => {
            with(|s| s.slide = Some(b));
            slide_to(ui, b, p.x);
        }
        ShotButton::Smaller => wheel_steps(ui, -1),
        ShotButton::Bigger => wheel_steps(ui, 1),
        ShotButton::Size => {}
    }
}

/// Troca a ferramenta (`None`: sem ferramenta, o modo de arrastar a área).
fn set_tool(ui: &mut Ui, tool: Option<Tool>) {
    end_typing(ui);
    with(|s| {
        s.tool = tool;
        s.picker = false;
        // A seleção de texto é da ferramenta de texto: saindo dela, some.
        if s.tool != Some(Tool::Ocr) {
            s.text_sel = None;
            s.text_anchor = None;
        }
    });
    damage_stage(ui);
    refresh_bar(ui);
}

/// O Esc com uma ferramenta: solta ela (o modo de arrastar a área); o próximo Esc fecha.
fn release_tool(ui: &mut Ui) {
    with(|s| s.esc_tool = s.tool.or(s.esc_tool));
    set_tool(ui, None);
    let p = with(|s| s.form).and_then(|f| ui.pointer_position(f));
    if let Some(p) = p {
        set_cursor(ui, cursor_at(p));
    }
}

/// O botão direito em `p` (form), com a área escolhida: abre o seletor ali, ou leva para ali o
/// que está aberto. Num texto (ou na moldura do que era digitado), as cores são as dele, e a
/// digitação nele continua. No meio de um arrasto, nada.
fn right_click(ui: &mut Ui, p: PointF) {
    let busy = with(|s| s.anchor.is_some() || s.drawing.is_some() || s.stroke.is_some() || s.adjust.is_some() || s.text_grab.is_some() || s.slide.is_some());
    if busy {
        return;
    }
    let framed = with(|s| s.left.take()).filter(|(m, b)| b.contains(p) && ui.contains(*m)).map(|(m, _)| m);
    let memo = framed.or_else(|| text_under(ui, p));
    if memo.is_none() || with(|s| s.typing) != memo {
        end_typing(ui);
    }
    let rect = memo.and_then(|m| memo_rect(ui, m));
    with(|s| {
        // As cores de outro texto ainda abertas: a troca dele termina aqui.
        commit_recolor(s);
        s.recolor = memo.zip(rect).and_then(|(memo, rect)| Some(Recolor { memo, from: text_of(s, memo)?.color, rect: rect.inflate(sx(s.k, 6.0)) }));
    });
    open_picker_at(ui, p);
}

/// O clique com o botão direito numa área escolhida: o seletor de cores abre ali.
fn open_picker_at(ui: &mut Ui, p: PointF) {
    with(|s| {
        s.picker = true;
        s.picker_at = Some(p);
        s.hover = None;
    });
    refresh_bar(ui);
}

/// O botão da barra (ou do seletor aberto) sob `p` (form).
fn button_at(p: PointF) -> Option<ShotButton> {
    with(|s| s.bar.as_ref().and_then(|b| b.buttons.iter().find(|(_, r)| r.contains(p)).map(|(b, _)| *b)))
}

// ---------------------------------------------------------------------------
// Mouse e teclado
// ---------------------------------------------------------------------------

/// O que há sob `p` (form) para o encaixe, da menor parte até a janela inteira.
fn snap_chain(s: &State, p: PointF) -> Vec<AreaRect> {
    snap_windows::chain_at(&s.windows, p.x.floor() as i32 + s.origin.0, p.y.floor() as i32 + s.origin.1)
}

/// A área do encaixe com o mouse em `p`. `None`: uma área já escolhida, ou um arrasto ou um
/// texto em andamento.
fn snap_rect(s: &State, p: PointF) -> Option<RectF> {
    let busy = s.anchor.is_some() || s.drawing.is_some() || s.stroke.is_some() || s.adjust.is_some() || s.text_grab.is_some() || s.typing.is_some() || s.picker;
    if busy || s.snap_off || s.editing {
        return None;
    }
    snap_target(s, p)
}

/// A janela (ou a parte dela) sob `p`, no form.
fn snap_target(s: &State, p: PointF) -> Option<RectF> {
    let chain = snap_chain(s, p);
    let a = chain.get(s.snap_up).or(chain.last())?;
    let at = |x: i32, y: i32| PointF::new(((x - s.origin.0) as f32).clamp(0.0, s.size.0), ((y - s.origin.1) as f32).clamp(0.0, s.size.1));
    Some(RectF::from_points(at(a.x, a.y), at(a.x + a.w, a.y + a.h)))
}

/// Com o Shift apertado (`held`), a área se encaixa na janela sob `p`; sem ele, some.
fn snap_to(ui: &mut Ui, p: PointF, held: bool) {
    let target = with(|s| {
        s.snap_off &= held;
        snap_rect(s, p).filter(|_| held)
    });
    let Some(r) = target else { return unsnap(ui) };
    if !with(|s| std::mem::replace(&mut s.snap, true)) {
        damage_stage(ui);
    }
    set_selection(ui, Some(r));
}

/// Acaba o encaixe sem escolher a janela (com o botão apertado, quem decide é o soltar dele).
fn unsnap(ui: &mut Ui) {
    if with(|s| s.anchor.is_none() && std::mem::take(&mut s.snap)) {
        set_selection(ui, None);
        damage_stage(ui);
    }
}

/// O Shift+arrastar até `p`: a junção das janelas (ou das partes, no passo da roda) dentro do
/// retângulo do arrasto ([`snap_windows::gather`]); recolher tira o que ficou de fora. A área
/// de trabalho vazia não entra: passar entre duas janelas não pega o monitor.
fn gather(ui: &mut Ui, p: PointF) {
    let r = with(|s| {
        let screen = |q: PointF| (q.x.floor() as i32 + s.origin.0, q.y.floor() as i32 + s.origin.1);
        let g = snap_windows::gather(&s.windows, screen(s.anchor?), screen(p), s.snap_up)?;
        let at = |x: i32, y: i32| PointF::new(((x - s.origin.0) as f32).clamp(0.0, s.size.0), ((y - s.origin.1) as f32).clamp(0.0, s.size.1));
        Some(RectF::from_points(at(g.x, g.y), at(g.x + g.w, g.y + g.h)))
    });
    if !with(|s| std::mem::replace(&mut s.gathering, true)) {
        log!("Print: Shift+arrastar juntando, mouse em ({:.0}, {:.0}), {}.", p.x, p.y, rect_text(r));
    }
    set_selection(ui, r);
}

/// A área para o log.
fn rect_text(r: Option<RectF>) -> String {
    r.map_or_else(|| "sem area".to_string(), |r| format!("area {:.0}x{:.0} em ({:.0}, {:.0})", r.width, r.height, r.x, r.y))
}

/// O apertar e o soltar do botão no palco, no log: o que o editor recebeu e em que estado
/// estava (o encaixe depende do botão principal e do Shift descido com o print aberto).
fn log_pointer(what: &str, e: &PointerEvent) {
    let (snap, dragging, editing, shift, sel, tool) = with(|s| (s.snap, s.anchor.is_some(), s.editing, s.shift, s.sel, s.tool));
    log!(
        "Print: {what} {:?} em ({:.0}, {:.0}); Shift no evento {}, na tecla {shift}; encaixe {snap}, arrasto {dragging}, escolhida {editing}, ferramenta {tool:?}, {}.",
        e.button,
        e.position.x,
        e.position.y,
        e.modifiers.shift,
        rect_text(sel)
    );
}

/// O Shift desta tela está apertado? (O do evento sozinho pode ser de antes do print.)
fn shift_held(shift: bool) -> bool {
    shift && with(|s| s.shift)
}

/// A roda com o Shift: para cima, o que contém a parte, até a janela inteira; para baixo, volta.
fn snap_wheel(ui: &mut Ui, steps: i32) {
    let Some(p) = with(|s| s.form).and_then(|f| ui.pointer_position(f)) else { return };
    with(|s| {
        let top = snap_chain(s, p).len().saturating_sub(1);
        s.snap_up = s.snap_up.min(top).saturating_add_signed(steps as isize).min(top);
    });
    snap_to(ui, p, true);
}

/// Apertou no palco (fora da barra e dos textos).
fn stage_down(ui: &mut Ui, e: &PointerEvent) {
    log_pointer("apertou", e);
    if e.button != PointerButton::Primary {
        return;
    }
    let p = e.position;
    let left = with(|s| s.left.take());
    let busy = with(|s| s.anchor.is_some() || s.drawing.is_some() || s.stroke.is_some() || s.adjust.is_some() || s.text_grab.is_some() || s.slide.is_some());
    if busy {
        return;
    }
    // Seletor de cores aberto: o clique fora dele só fecha.
    if with(|s| std::mem::replace(&mut s.picker, false)) {
        refresh_bar(ui);
        return;
    }
    // Encaixada numa janela: soltar sem arrastar a escolhe; arrastar junta as outras ([`gather`]).
    if with(|s| {
        if s.snap {
            s.prev_sel = None;
            s.anchor = Some(p);
        }
        s.snap
    }) {
        return;
    }
    let (editing, sel, width, color, tool, k) = with(|s| (s.editing, s.sel, s.width, an::with_opacity(s.color, tool_opacity(s)), s.tool, s.k));
    // Com uma área escolhida, o Shift+clique (fora ou dentro dela) troca pela janela ou parte
    // clicada: soltar sem arrastar a escolhe; arrastando, junta as do arrasto, e sem nada a de
    // antes volta.
    let snap_at = with(|s| snap_target(s, p)).filter(|_| editing && sel.is_some() && shift_held(e.modifiers.shift));
    // Um texto já escrito (com qualquer ferramenta), ou a moldura do que estava sendo digitado:
    // arrastar o leva; o clique volta a editar. As alças da área valem mais.
    let edge = sel.filter(|_| editing).and_then(|r| handle_at(r, p, k));
    let at = p;
    let p = match sel {
        Some(r) if editing && edge.is_none() => onto_area(r, p, k),
        _ => p,
    };
    if snap_at.is_none() && sel.is_some() && edge.is_none() {
        let framed = left.filter(|(m, b)| b.contains(p) && ui.contains(*m)).map(|(m, _)| m);
        if let Some(memo) = framed.or_else(|| text_under(ui, p)) {
            end_typing(ui);
            if let Some(at) = ui.control(memo).map(|c| (c.left(), c.top())) {
                with(|s| s.text_grab = Some(TextGrab { memo, from: p, at, moved: false, typing: framed.is_some() }));
                return;
            }
        }
    }
    // Uma alça (com qualquer ferramenta) puxa os lados; dentro, sem ferramenta, arrastar
    // move a área inteira (com o Shift, sobre uma janela, vale o encaixe).
    let grab = sel.filter(|_| editing).and_then(|r| edge.or_else(|| (tool.is_none() && snap_at.is_none() && r.contains(p)).then_some(Grab::Move)).map(|g| (g, r)));
    if let Some((g, r)) = grab {
        end_typing(ui);
        with(|s| s.adjust = Some((g, at, r)));
        return;
    }
    if let Some(r) = snap_at {
        end_typing(ui);
        with(|s| {
            s.prev_sel = s.sel;
            s.editing = false;
            s.snap = true;
            s.anchor = Some(p);
        });
        set_selection(ui, Some(r));
        damage_stage(ui);
        refresh_bar(ui);
        return;
    }
    if editing && sel.is_some_and(|r| r.contains(p)) {
        let (x, y) = (p.x, p.y);
        match tool {
            // A ferramenta de texto: o arrasto seleciona as palavras do caminho (sem palavras
            // ainda, nada).
            Some(Tool::Ocr) => {
                end_typing(ui);
                with(|s| {
                    s.text_anchor = word_at(s, p);
                    s.text_sel = s.text_anchor.map(|i| (i, i));
                });
                damage_stage(ui);
                refresh_bar(ui);
                return;
            }
            Some(Tool::Text) => {
                end_typing(ui);
                new_text(ui, p);
                return;
            }
            // O Ponteiro: o clique o põe ali (o ponto quente no clique), como a prévia mostra.
            Some(Tool::Pointer) => {
                end_typing(ui);
                let mark = with(|s| {
                    let p = pt::Pointer { x, y, kind: s.pointer_kind, size: s.pointer_size, angle: s.pointer_angle, own: s.pointer_own };
                    s.items.push(Item::Mark(an::Mark::Pointer(p)));
                    p
                });
                damage_stage_part(ui, mark.bounds());
                return;
            }
            // O lápis e o marca-texto: o traço segue o mouse até soltar.
            Some(t) if t.freehand() => {
                end_typing(ui);
                with(|s| s.stroke = Some(an::Stroke { points: vec![(x, y)], width, color, marker: t == Tool::Marker }));
            }
            // A linha, a seta e o retângulo: do ponto inicial ao final.
            _ => {
                end_typing(ui);
                with(|s| s.drawing = Some(an::Arrow { x1: x, y1: y, x2: x, y2: y, width, color }));
            }
        }
        damage_stage(ui);
        return;
    }
    // Fora: outra área (a de antes volta se for só um clique). A barra sai.
    let p = with(|s| inside(s, p));
    end_typing(ui);
    with(|s| {
        s.prev_sel = s.sel;
        s.editing = false;
        s.anchor = Some(p);
    });
    refresh_bar(ui);
    damage_stage(ui);
    set_selection(ui, Some(RectF::new(p.x, p.y, 0.0, 0.0)));
}

/// O cursor no ponto `p` (sem arrasto).
fn cursor_at(p: PointF) -> &'static str {
    with(|s| {
        let Some(r) = s.sel.filter(|_| s.editing) else { return "crosshair" };
        if let Some(g) = handle_at(r, p, s.k) {
            return grab_cursor(g);
        }
        let p = onto_area(r, p, s.k);
        match (r.contains(p), s.tool) {
            (true, None) => "move",
            (true, Some(Tool::Text | Tool::Ocr)) => "text",
            // A prévia é o cursor.
            (true, Some(Tool::Pointer)) => "none",
            _ => "crosshair",
        }
    })
}

fn stage_move(ui: &mut Ui, e: &PointerEvent) {
    let p = e.position;
    expire_notice(ui);
    with(|s| s.left = None);
    // Levando um texto: o ponto pego não sai da área (o texto fica sempre ao alcance).
    if let Some((mut g, sel, k)) = with(|s| Some((s.text_grab?, s.sel?, s.k))) {
        if !g.moved && (p.x - g.from.x).abs().max((p.y - g.from.y).abs()) < sx(k, 4.0) {
            return;
        }
        g.moved = true;
        with(|s| s.text_grab = Some(g));
        let to = PointF::new(p.x.clamp(sel.x, sel.right()), p.y.clamp(sel.y, sel.bottom()));
        put_text(ui, g.memo, g.at.0 + to.x - g.from.x, g.at.1 + to.y - g.from.y);
        return;
    }
    // Selecionando o texto: até a palavra sob o mouse.
    if with(|s| s.text_anchor.is_some()) {
        select_text_to(ui, p);
        return;
    }
    // Movendo a área ou puxando uma alça: a barra vai junto.
    if let Some((g, from, r0)) = with(|s| s.adjust) {
        let b = with(|s| limits(s));
        let r = adjusted(r0.offset(-b.x, -b.y), g, p.x - from.x, p.y - from.y, b.width, b.height);
        set_selection(ui, Some(r.offset(b.x, b.y)));
        move_bar(ui);
        return;
    }
    // O traço livre: um ponto a cada passo do mouse; repinta só o pedaço novo.
    let piece = with(|s| {
        let k = s.stroke.as_mut()?;
        let &(lx, ly) = k.points.last()?;
        if (p.x - lx).abs() < 1.0 && (p.y - ly).abs() < 1.0 {
            return Some(None);
        }
        // O marca-texto anda em trechos retos: o fim do trecho atual muda com o mouse, então
        // repinta o traço de antes e o de agora.
        let before = k.marker.then(|| k.bounds());
        k.points.push((p.x, p.y));
        Some(Some(match before {
            Some(b) => b.union(k.bounds()),
            None => an::points_bounds(&[(lx, ly), (p.x, p.y)], k.drawn_width()),
        }))
    });
    if let Some(piece) = piece {
        if let Some(r) = piece {
            damage_stage_part(ui, r);
        }
        return;
    }
    if let Some((old, new)) = with(|s| {
        let tool = s.tool;
        let a = s.drawing.as_mut()?;
        let old = drag_mark(*a, tool).bounds();
        (a.x2, a.y2) = (p.x, p.y);
        Some((old, drag_mark(*a, tool).bounds()))
    }) {
        damage_stage_part(ui, old);
        damage_stage_part(ui, new);
        return;
    }
    if let Some(a) = with(|s| s.anchor) {
        // A mão treme no clique: a janela encaixada só sai com um arrasto de verdade.
        if with(|s| s.snap && (p.x - a.x).abs().max((p.y - a.y).abs()) < sx(s.k, 6.0)) {
            return;
        }
        // Encaixada (o Shift apertado no clique): arrastar junta o que o mouse encontra.
        if with(|s| s.snap) {
            gather(ui, p);
            return;
        }
        set_selection(ui, Some(RectF::from_points(a, with(|s| inside(s, p)))));
        return;
    }
    snap_to(ui, p, shift_held(e.modifiers.shift));
    // A prévia do Ponteiro segue o mouse dentro da área (fora dela e nas alças, some).
    let on_text = with(|s| s.text_box.is_some_and(|b| b.contains(p))) || text_under(ui, p).is_some();
    let on_handle = with(|s| s.sel.is_some_and(|r| handle_at(r, p, s.k).is_some()));
    let preview = with(|s| {
        let r = s.sel.filter(|_| s.editing && s.tool == Some(Tool::Pointer) && !on_text && !on_handle)?;
        Some(onto_area(r, p, s.k)).filter(|p| r.contains(*p))
    });
    move_preview(ui, preview);
    // Sobre um texto já escrito, ou a moldura do que se digita: dá para arrastar.
    set_cursor(ui, if on_text && !on_handle { "move" } else { cursor_at(p) });
}

fn stage_up(ui: &mut Ui, e: &PointerEvent) {
    log_pointer("soltou", e);
    if e.button == PointerButton::Secondary {
        // Com a área escolhida, o botão direito abre o seletor de cores ali.
        if with(|s| s.editing && s.sel.is_some()) {
            right_click(ui, e.position);
            return;
        }
        // Escolhendo a área (no print), cancela; na janela do NoOBS, não joga a edição fora.
        if WHICH.get() == SHOT {
            cancel(ui);
        }
        return;
    }
    let p = e.position;
    if let Some(g) = with(|s| s.text_grab.take()) {
        let now = ui.control(g.memo).map(|c| (c.left(), c.top()));
        if let Some((x, y)) = now.filter(|_| g.moved) {
            with(|s| s.items.push(Item::Moved { memo: g.memo, dx: x - g.at.0, dy: y - g.at.1 }));
        }
        if !g.moved || g.typing {
            edit_text(ui, g.memo);
        }
        refresh_bar(ui);
        return;
    }
    if with(|s| s.adjust.take()).is_some() {
        refresh_bar(ui);
        return;
    }
    if with(|s| s.text_anchor.take()).is_some() {
        select_text_to(ui, p);
        refresh_bar(ui);
        return;
    }
    // O traço livre entra como está (um clique sem arrasto vira um pingo no lápis; no
    // marca-texto, que só pinta para o lado do arrasto, não vira nada).
    if let Some(k) = with(|s| s.stroke.take()) {
        if k.marker && k.points.len() < 2 {
            damage_stage_part(ui, k.bounds());
            return;
        }
        let area = k.bounds();
        with(|s| s.items.push(Item::Mark(an::Mark::Stroke(k))));
        damage_stage_part(ui, area);
        return;
    }
    if let Some(mut a) = with(|s| s.drawing.take()) {
        (a.x2, a.y2) = (p.x, p.y);
        let mark = drag_mark(a, with(|s| s.tool));
        let tiny = match &mark {
            an::Mark::Rect(f) => f.is_tiny(),
            _ => a.is_tiny(),
        };
        let area = mark.bounds();
        if !tiny {
            with(|s| s.items.push(Item::Mark(mark)));
        }
        damage_stage_part(ui, area);
        return;
    }
    let Some(a) = with(|s| s.anchor.take()) else { return };
    // Encaixada, vale a janela (ou a junção do Shift+arrastar, que pode ter ficado vazia).
    let snapped = with(|s| {
        if std::mem::take(&mut s.gathering) {
            log!("Print: Shift+arrastar terminou com {}.", rect_text(s.sel));
        }
        if !std::mem::take(&mut s.snap) {
            return None;
        }
        s.snap_off = true;
        Some(s.sel)
    });
    let r = snapped.unwrap_or_else(|| Some(RectF::from_points(a, with(|s| inside(s, p))))).unwrap_or_default();
    if r.width >= MIN_SIZE && r.height >= MIN_SIZE {
        // A área do print fica, com a barra; as marcas vêm depois.
        // Num print salvo, quem arredonda são os pixels dele (`Edit::pixels`).
        let r = if with(|s| s.edit.is_some()) { r } else { RectF::new(r.x.round(), r.y.round(), r.width.round(), r.height.round()) };
        with(|s| {
            s.editing = true;
            s.prev_sel = None;
        });
        set_selection(ui, Some(r));
        log!("Print: area {}x{} em ({}, {}).", r.width, r.height, r.x, r.y);
    } else {
        // Clique sem arrasto: a de antes volta (se havia).
        let prev = with(|s| s.prev_sel.take());
        set_selection(ui, prev);
        with(|s| s.editing = prev.is_some());
    }
    damage_stage(ui);
    refresh_bar(ui);
    set_cursor(ui, cursor_at(p));
}

/// A barra: `p` local → form.
fn bar_point(p: PointF) -> PointF {
    with(|s| s.bar.as_ref().map_or(p, |b| {
        let a = b.area();
        PointF::new(p.x + a.x, p.y + a.y)
    }))
}

fn bar_down(ui: &mut Ui, e: &PointerEvent) {
    if e.button != PointerButton::Primary {
        return;
    }
    let p = bar_point(e.position);
    let Some(b) = button_at(p) else {
        // O vão entre a barra e o seletor aberto longe dela: é clique fora, e fecha.
        if with(|s| std::mem::replace(&mut s.picker, false)) {
            refresh_bar(ui);
        }
        return;
    };
    // Seletor aberto e um botão da barra: fecha ele e o botão funciona (menos o da cor,
    // que era o que fechava).
    let picker = with(|s| s.picker);
    if picker && !matches!(b, ShotButton::Color(_) | ShotButton::Hue | ShotButton::Opacity | ShotButton::PointerKind(_) | ShotButton::PointerOwn) {
        with(|s| s.picker = false);
        refresh_bar(ui);
        if matches!(b, ShotButton::ColorMenu | ShotButton::PointerMenu) {
            return;
        }
    }
    run_button(ui, b, p);
}

fn bar_move(ui: &mut Ui, e: &PointerEvent) {
    let p = bar_point(e.position);
    if let Some(b) = with(|s| s.slide) {
        slide_to(ui, b, p.x);
        return;
    }
    let b = button_at(p);
    if let Some(bar) = with(|s| s.bar_id) {
        let _ = ui.set_prop(bar, "cursor", if b.is_some_and(|b| b != ShotButton::Size) { "pointer" } else { "default" });
    }
    set_hover(ui, b);
}

fn bar_up(ui: &mut Ui, e: &PointerEvent) {
    if e.button == PointerButton::Secondary {
        // O controle da barra cobre também o vão até o seletor aberto: ali é como no palco.
        let p = bar_point(e.position);
        let gap = with(|s| s.bar.as_ref().is_some_and(|b| !b.rect.contains(p) && b.picker.is_some_and(|r| !r.contains(p))));
        if gap {
            right_click(ui, p);
        }
        return;
    }
    // Escolhida a matiz, o seletor fecha; a opacidade o deixa aberto (para a cor, ou outro ajuste).
    if with(|s| s.slide.take()) == Some(ShotButton::Hue) {
        with(|s| s.picker = false);
        refresh_bar(ui);
    }
}

/// O teclado do form (antes do controle com o foco). Engole o que é do editor; o resto
/// vai ao Memo em edição.
fn key_down(ui: &mut Ui, k: &KeyEvent) {
    if k.key == Key::Shift {
        let (form, first) = with(|s| (s.form, !std::mem::replace(&mut s.shift, true)));
        let pos = form.and_then(|f| ui.pointer_position(f));
        // A tecla repete enquanto fica apertada: só a primeira descida vai ao log.
        if first {
            log!("Print: Shift desceu, mouse em {}.", pos.map_or_else(|| "lugar nenhum".to_string(), |p| format!("({:.0}, {:.0})", p.x, p.y)));
        }
        if let Some(p) = pos {
            snap_to(ui, p, true);
        }
        return;
    }
    let (ctrl, shift) = (k.modifiers.ctrl, k.modifiers.shift);
    let (editing, typing, picker, tool) = with(|s| (s.editing, s.typing.is_some(), s.picker, s.tool));
    let style_bit = match k.key {
        Key::Char('b') => Some(an::STYLE_BOLD),
        Key::Char('i') => Some(an::STYLE_ITALIC),
        Key::Char('s') => Some(an::STYLE_UNDERLINE),
        _ => None,
    };
    match k.key {
        // Com o seletor de cores aberto, o Esc só fecha ele.
        Key::Escape if picker => {
            with(|s| s.picker = false);
            refresh_bar(ui);
        }
        // Digitando, o Esc e o Enter só terminam o texto (Shift+Enter: nova linha, no Memo).
        Key::Escape if typing => end_typing(ui),
        Key::Enter if typing && !shift => end_typing(ui),
        _ if ctrl && style_bit.is_some() && (typing || tool == Some(Tool::Text)) => toggle_text_style(ui, style_bit.unwrap_or(0)),
        // Digitando, o Ctrl+C copia o trecho selecionado do texto (o Memo faz) ou, sem seleção, o
        // print. O Memo só pode ser lido depois do evento dele.
        Key::Char('c') if ctrl && !shift && typing && editing => {
            if let Some(memo) = with(|s| s.typing) {
                let which = WHICH.get();
                ui.poster().post_to(memo, move |ui| {
                    at(which, || {
                        let none = matches!(ui.get_prop(memo, "sel_length"), Ok(PropValue::Int(0)));
                        if none && with(|s| s.open && s.typing == Some(memo)) {
                            finish(ui, ShotAction::Copy);
                        }
                    })
                });
            }
            return;
        }
        // O resto do teclado é do texto (as setas, Home, End, Ctrl+A/X/V/Z...).
        _ if typing => return,
        // Com uma ferramenta, o Esc solta ela (o modo de arrastar); o próximo fecha.
        Key::Escape if editing && tool.is_some() => release_tool(ui),
        Key::Escape if WHICH.get() == EDIT => cancel(ui),
        Key::Escape => with(|s| s.esc_down = true),
        Key::Enter if editing => finish(ui, if shift { ShotAction::SaveOpen } else { ShotAction::Save }),
        // O texto: Ctrl+Shift+C sempre; o Ctrl+C, com texto selecionado (sem, é a imagem).
        Key::Char('c' | 'C') if ctrl && editing && (shift || with(|s| !selected_words(s).is_empty())) => copy_text(ui),
        Key::Char('c') if ctrl && editing => finish(ui, ShotAction::Copy),
        Key::Char('p') if ctrl && editing => finish(ui, ShotAction::Pin),
        // Com a ferramenta de texto, Ctrl+A seleciona o texto todo da área.
        Key::Char('a') if ctrl && editing && tool == Some(Tool::Ocr) => {
            with(|s| {
                let ids = words_in_area(s);
                s.text_sel = ids.first().zip(ids.last()).map(|(a, b)| (*a, *b));
            });
            damage_stage(ui);
            refresh_bar(ui);
        }
        Key::Char('z') if ctrl => undo(ui),
        _ => return,
    }
    ui.suppress_key();
}

/// Liga os eventos do form recém-criado.
fn wire(ui: &mut Ui, f: &crate::generated::FrmPrintComponents) {
    let (stage, bar, form) = (f.pnlShotStage.id, f.pnlShotBar.id, f.form.id);
    let which = WHICH.get();
    ui.on_paint(stage, move |canvas, ctx, _| at(which, || paint_stage(canvas, ctx)));
    ui.on_paint(bar, move |canvas, ctx, _| at(which, || paint_bar(canvas, ctx)));
    on(ui, stage, "on_pointer_down", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            stage_down(ui, e);
        }
    });
    on(ui, stage, "on_pointer_move", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            stage_move(ui, e);
        }
    });
    on(ui, stage, "on_pointer_up", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            stage_up(ui, e);
        }
    });
    for id in [stage, bar] {
        on(ui, id, "on_wheel", |ui, _, args| {
            if let EventArgs::Wheel(e) = args {
                wheel(ui, e);
            }
        });
    }
    // O mouse saiu do palco (para a barra, um texto ou fora da tela): a prévia do Ponteiro some.
    on(ui, stage, "on_pointer_leave", |ui, _, _| {
        move_preview(ui, None);
        // Sair do palco no meio de um encaixe ou arrasto apaga o encaixe: vai ao log.
        if with(|s| s.snap || s.anchor.is_some()) {
            log!("Print: o mouse saiu do palco com o encaixe ou um arrasto.");
        }
        unsnap(ui);
    });
    on(ui, bar, "on_pointer_down", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            bar_down(ui, e);
        }
    });
    on(ui, bar, "on_pointer_move", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            bar_move(ui, e);
        }
    });
    on(ui, bar, "on_pointer_up", |ui, _, args| {
        if let EventArgs::Pointer(e) = args {
            bar_up(ui, e);
        }
    });
    on(ui, bar, "on_pointer_leave", |ui, _, _| {
        if with(|s| s.slide.is_none()) {
            set_hover(ui, None);
        }
    });
    // Na janela do NoOBS, o teclado vem por ela ([`edit_key`]) e pelos textos ([`wire_memo`]).
    if which == EDIT {
        return;
    }
    on(ui, form, "on_key_down", |ui, _, args| {
        if let EventArgs::Key(k) = args {
            key_down(ui, k);
        }
    });
    // O Esc cancela ao subir: a descida e a subida ficam as duas com o editor (um Esc já
    // apertado quando o print abriu só sobe aqui, e não cancela).
    on(ui, form, "on_key_up", |ui, _, args| {
        if let EventArgs::Key(k) = args {
            if k.key == Key::Shift {
                with(|s| {
                    s.shift = false;
                    s.snap_off = false;
                });
                log!("Print: Shift subiu.");
                unsnap(ui);
            }
            if k.key == Key::Escape && with(|s| std::mem::take(&mut s.esc_down)) {
                ui.suppress_key();
                cancel(ui);
            }
        }
    });
}

#[cfg(test)]
#[path = "print_editor_tests.rs"]
mod tests;
