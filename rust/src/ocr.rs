//! O texto de uma imagem pelo OCR do próprio Windows (`Windows.Media.Ocr`), sem nada
//! externo e sem internet: o mesmo das "Ações de texto" da Ferramenta de Captura.
//!
//! O idioma é o do perfil do usuário (os pacotes de reconhecimento instalados no Windows);
//! sem nenhum, não há OCR, e o motivo volta para quem pediu. A imagem maior que o limite do
//! Windows (`OcrEngine::MaxImageDimension`) é lida em pedaços. Bloqueia: rode numa thread.

/// Uma palavra reconhecida: o texto, onde ela está (pixels da imagem) e a linha dela (as
/// palavras vêm na ordem de leitura, linha por linha).
#[derive(Debug, Clone, PartialEq)]
pub struct Word {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub line: usize,
}

/// O texto das palavras `words` (na ordem de leitura): as da mesma linha separadas por
/// espaço, uma linha por quebra.
pub fn text_of<'a>(words: impl IntoIterator<Item = &'a Word>) -> String {
    let mut out = String::new();
    let mut line = None;
    for w in words {
        match line {
            Some(l) if l == w.line => out.push(' '),
            Some(_) => out.push('\n'),
            None => {}
        }
        out.push_str(&w.text);
        line = Some(w.line);
    }
    out
}

/// Os pedaços (x, y, largura, altura) de uma imagem `w`×`h` em que nenhum lado passa de `max`.
pub fn tiles(w: u32, h: u32, max: u32) -> Vec<(u32, u32, u32, u32)> {
    let max = max.max(1);
    let (nx, ny) = (w.div_ceil(max).max(1), h.div_ceil(max).max(1));
    let (tw, th) = (w.div_ceil(nx), h.div_ceil(ny));
    let mut out = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (i * tw, j * th);
            if x < w && y < h {
                out.push((x, y, tw.min(w - x), th.min(h - y)));
            }
        }
    }
    out
}

/// As palavras de `rgba` (`w`×`h`) e o idioma usado. `Err`: o motivo de não ter OCR (nenhum
/// idioma instalado, a imagem não abriu...).
#[cfg(windows)]
pub fn recognize(rgba: &[u8], w: u32, h: u32) -> Result<(Vec<Word>, String), String> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;

    if w == 0 || h == 0 || rgba.len() < w as usize * h as usize * 4 {
        return Err("imagem vazia".into());
    }
    // SAFETY: inicia o COM desta thread (a de quem chama, uma worker); repetir não faz mal.
    let _ = unsafe { windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED) };
    let engine = engine()?;
    let lang = engine.RecognizerLanguage().and_then(|l| l.LanguageTag()).map(|t| t.to_string()).unwrap_or_default();
    let max = OcrEngine::MaxImageDimension().unwrap_or(2600);
    let fail = |what: &str, e: windows::core::Error| format!("{what}: {}", e.message());
    let mut words = Vec::new();
    let mut line = 0usize;
    for (tx, ty, tw, th) in tiles(w, h, max) {
        // O pedaço em BGRA, como o SoftwareBitmap quer.
        let mut bgra = Vec::with_capacity(tw as usize * th as usize * 4);
        for row in ty..ty + th {
            let start = (row as usize * w as usize + tx as usize) * 4;
            for px in rgba[start..start + tw as usize * 4].chunks_exact(4) {
                bgra.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
        }
        let writer = DataWriter::new().map_err(|e| fail("DataWriter", e))?;
        writer.WriteBytes(&bgra).map_err(|e| fail("WriteBytes", e))?;
        let buffer = writer.DetachBuffer().map_err(|e| fail("DetachBuffer", e))?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Bgra8, tw as i32, th as i32).map_err(|e| fail("SoftwareBitmap", e))?;
        let result = engine.RecognizeAsync(&bitmap).and_then(|op| op.get()).map_err(|e| fail("RecognizeAsync", e))?;
        let lines = result.Lines().map_err(|e| fail("Lines", e))?;
        for i in 0..lines.Size().unwrap_or(0) {
            let Ok(l) = lines.GetAt(i) else { continue };
            let Ok(list) = l.Words() else { continue };
            for j in 0..list.Size().unwrap_or(0) {
                let Ok(wd) = list.GetAt(j) else { continue };
                let (Ok(text), Ok(r)) = (wd.Text(), wd.BoundingRect()) else { continue };
                words.push(Word { text: text.to_string(), x: tx as f32 + r.X, y: ty as f32 + r.Y, w: r.Width, h: r.Height, line });
            }
            line += 1;
        }
    }
    Ok((words, lang))
}

/// O reconhecedor do idioma do usuário; sem ele, o primeiro instalado.
#[cfg(windows)]
fn engine() -> Result<windows::Media::Ocr::OcrEngine, String> {
    use windows::Media::Ocr::OcrEngine;
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(e);
    }
    let langs = OcrEngine::AvailableRecognizerLanguages().map_err(|e| e.message())?;
    if langs.Size().unwrap_or(0) == 0 {
        return Err("nenhum idioma de reconhecimento de texto instalado no Windows".into());
    }
    let first = langs.GetAt(0).map_err(|e| e.message())?;
    OcrEngine::TryCreateFromLanguage(&first).map_err(|_| "o reconhecimento de texto do Windows não abriu".to_string())
}

#[cfg(not(windows))]
pub fn recognize(_rgba: &[u8], _w: u32, _h: u32) -> Result<(Vec<Word>, String), String> {
    Err("só no Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, line: usize) -> Word {
        Word { text: text.into(), x: 0.0, y: 0.0, w: 1.0, h: 1.0, line }
    }

    #[test]
    fn texto_por_linha() {
        let ws = [word("Olá", 0), word("mundo", 0), word("segunda", 1), word("linha", 1), word("fim", 3)];
        assert_eq!(text_of(&ws), "Olá mundo\nsegunda linha\nfim");
        assert_eq!(text_of(&ws[2..3]), "segunda");
        assert_eq!(text_of(&[]), "");
    }

    #[test]
    fn pedacos_cabem_no_limite() {
        assert_eq!(tiles(1000, 500, 2600), vec![(0, 0, 1000, 500)]);
        let t = tiles(7680, 2160, 2600);
        assert_eq!(t.len(), 3);
        assert!(t.iter().all(|&(_, _, w, h)| w <= 2600 && h <= 2600));
        assert_eq!(t.iter().map(|&(_, _, w, _)| w).sum::<u32>(), 7680);
        assert_eq!(t.last(), Some(&(5120, 0, 2560, 2160)));
    }

    /// O OCR de verdade numa imagem lisa: sem texto, ou sem idioma instalado (aí o motivo).
    #[test]
    fn imagem_sem_texto() {
        let rgba: Vec<u8> = (0..200 * 100).flat_map(|_| [255u8, 255, 255, 255]).collect();
        match recognize(&rgba, 200, 100) {
            Ok((words, _)) => assert!(words.is_empty(), "{words:?}"),
            Err(e) => assert!(!e.is_empty()),
        }
        assert!(recognize(&[], 0, 0).is_err());
    }
}
