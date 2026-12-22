//! O texto de uma imagem pelo OCR do sistema, pelo Aylis (o `WindowsOcr`, que usa o
//! `Windows.Media.Ocr`), sem nada externo e sem internet: o mesmo das "Ações de texto" da
//! Ferramenta de Captura.
//!
//! O idioma é o do sistema (os pacotes de reconhecimento instalados no Windows); sem nenhum,
//! não há OCR, e o motivo volta para quem pediu. A imagem grande é lida em pedaços pelo
//! próprio Aylis. Bloqueia: rode numa thread. A feature `ocr` do aylis vem do `ocrPrint` (um
//! `TextRecognizer`) no frmPrint.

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

/// As palavras de `rgba` (`w`×`h`) e o idioma usado. `Err`: o motivo de não ter OCR (nenhum
/// idioma instalado, a imagem não abriu...).
pub fn recognize(rgba: &[u8], w: u32, h: u32) -> Result<(Vec<Word>, String), String> {
    use aylis::core::providers::OcrProvider;
    if w == 0 || h == 0 || rgba.len() < w as usize * h as usize * 4 {
        return Err("imagem vazia".into());
    }
    // No Windows, o OCR do sistema; no Linux, o Tesseract (o pacote `tesseract-ocr` e as
    // línguas, `tesseract-ocr-por`...), carregado na hora: sem ele, o motivo volta no `Err`.
    #[cfg(windows)]
    let provider = aylis::providers::WindowsOcr;
    #[cfg(not(windows))]
    let provider = aylis::providers::TesseractOcr;
    // Para o log: as línguas que o sistema reconhece (o Aylis escolhe a do usuário entre elas).
    let lang = provider.languages().join(", ");
    let image = aylis::core::Image::rgba(w, h, rgba[..w as usize * h as usize * 4].to_vec());
    // A língua vazia: a do sistema (a do perfil do usuário, ou a primeira instalada).
    let result = (provider.recognizer())(&image, "")?;
    let mut words = Vec::new();
    for (line, l) in result.lines.iter().enumerate() {
        for wd in &l.words {
            words.push(Word { text: wd.text.clone(), x: wd.x, y: wd.y, w: wd.width, h: wd.height, line });
        }
    }
    Ok((words, lang))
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
