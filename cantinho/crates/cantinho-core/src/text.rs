//! Limpeza de textos vindos de fora, com as mesmas regras dos quadros do Yoru.

/// Controles e marcas que invertem a direção do texto na tela.
fn is_unwanted(c: char) -> bool {
    c.is_ascii_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn limit(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}

/// Cor `#rrggbb`; qualquer outra coisa vira a padrão.
pub fn hex_color(s: &str, default: &str) -> String {
    let valid = s
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()));
    if valid { s } else { default }.to_string()
}

/// Uma linha só: quebras viram espaço e espaços repetidos se juntam.
pub fn clean_line(s: &str, max_chars: usize) -> String {
    let flat: String = s
        .chars()
        .map(|c| {
            if matches!(c, '\t' | '\n' | '\r') {
                ' '
            } else {
                c
            }
        })
        .filter(|&c| !is_unwanted(c))
        .collect();
    let joined = flat.split_whitespace().collect::<Vec<_>>().join(" ");
    limit(&joined, max_chars)
}

/// Texto com quebras de linha; no máximo uma linha em branco seguida.
pub fn clean_text(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut newlines = 0;
    for c in s.chars().filter(|&c| c == '\n' || !is_unwanted(c)) {
        newlines = if c == '\n' { newlines + 1 } else { 0 };
        if newlines <= 2 {
            out.push(c);
        }
    }
    limit(out.trim(), max_chars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_strips_controls_bidi_and_collapses() {
        assert_eq!(clean_line("  a\t\nb\u{202E}c\u{7}  ", 100), "a bc");
    }

    #[test]
    fn text_keeps_newlines() {
        assert_eq!(clean_text("a\n\n\n\nb\u{2066}", 100), "a\n\nb");
    }

    #[test]
    fn limits_count_chars_not_bytes() {
        assert_eq!(clean_line("ééééé", 3), "ééé");
    }
}
