pub(crate) fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn find_latex_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    while i < bytes.len() {
        match bytes[i] {
            b'$' => return Some(i),
            b'\n' => return None,
            _ => i += 1,
        }
    }
    None
}

fn is_valid_latex_span(inner: &str) -> bool {
    let mut chars = inner.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let last = chars.next_back().unwrap_or(first);
    !first.is_whitespace() && !last.is_whitespace()
}

pub(crate) fn inline_to_html(escaped: &str) -> String {
    let bytes = escaped.as_bytes();
    let mut out = String::with_capacity(escaped.len());
    let mut cursor = 0;
    while cursor < bytes.len() {
        let Some(rel) = bytes[cursor..].iter().position(|&b| b == b'$') else {
            out.push_str(&escaped[cursor..]);
            break;
        };
        let open = cursor + rel;
        out.push_str(&escaped[cursor..open]);
        if let Some(close) = find_latex_end(bytes, open + 1) {
            let inner = &escaped[open + 1..close];
            if is_valid_latex_span(inner) {
                let attr = inner.replace('"', "&quot;");
                out.push_str("<span data-latex=\"");
                out.push_str(&attr);
                out.push_str("\">");
                out.push_str(inner);
                out.push_str("</span>");
                cursor = close + 1;
                continue;
            }
        }
        out.push('$');
        cursor = open + 1;
    }
    out
}

pub(crate) fn text_to_html(text: &str) -> String {
    let mut out = String::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw).trim();
        if line.is_empty() {
            continue;
        }
        out.push_str("<p dir=\"auto\">");
        out.push_str(&inline_to_html(&escape_html(line)));
        out.push_str("</p>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_inline_latex_and_escapes_html() {
        assert_eq!(
            text_to_html("Hitung $x^2$ sekarang"),
            "<p dir=\"auto\">Hitung <span data-latex=\"x^2\">x^2</span> sekarang</p>"
        );
        assert_eq!(
            text_to_html("a < b & \"c\""),
            "<p dir=\"auto\">a &lt; b &amp; &quot;c&quot;</p>"
        );
        assert_eq!(
            text_to_html("$a\"b$"),
            "<p dir=\"auto\"><span data-latex=\"a&quot;b\">a&quot;b</span></p>"
        );
        assert_eq!(
            text_to_html("Satu\n\nDua\r\nTiga"),
            "<p dir=\"auto\">Satu</p><p dir=\"auto\">Dua</p><p dir=\"auto\">Tiga</p>"
        );
        assert_eq!(text_to_html("   "), "");
        assert_eq!(
            text_to_html("Harga $5 dan $6"),
            "<p dir=\"auto\">Harga $5 dan $6</p>"
        );
        assert_eq!(
            text_to_html("Harga $5 dan $x^2$"),
            "<p dir=\"auto\">Harga $5 dan <span data-latex=\"x^2\">x^2</span></p>"
        );
        assert_eq!(
            text_to_html("مَا مَعْنَى كِتَابٌ؟"),
            "<p dir=\"auto\">مَا مَعْنَى كِتَابٌ؟</p>"
        );
        assert_eq!(
            inline_to_html("Hasil $2+3$ &amp; lainnya"),
            "Hasil <span data-latex=\"2+3\">2+3</span> &amp; lainnya"
        );
    }
}
