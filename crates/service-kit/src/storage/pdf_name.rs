use super::sigv4::uri_encode_bytes;

const MAX_STEM_CHARS: usize = 100;

pub(super) fn inline_pdf(original_name: &str) -> String {
    let stem = clean_stem(original_name);
    let plain: String = stem
        .chars()
        .map(|c| if c.is_ascii() && c != '%' { c } else { '_' })
        .collect();
    let encoded = uri_encode_bytes(stem.as_bytes());
    format!("inline; filename=\"{plain}.pdf\"; filename*=UTF-8''{encoded}.pdf")
}

fn clean_stem(original_name: &str) -> String {
    let stem = original_name
        .rsplit_once('.')
        .filter(|(_, extension)| extension.eq_ignore_ascii_case("pdf"))
        .map_or(original_name, |(stem, _)| stem);
    let cleaned: String = stem
        .chars()
        .take(MAX_STEM_CHARS)
        .map(|c| if is_unsafe(c) { '_' } else { c })
        .collect();
    let trimmed = cleaned.trim_matches([' ', '.']);
    if trimmed.is_empty() {
        "document".to_owned()
    } else {
        trimmed.to_owned()
    }
}

const fn is_unsafe(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '"' | '/'
                | '\\'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}
