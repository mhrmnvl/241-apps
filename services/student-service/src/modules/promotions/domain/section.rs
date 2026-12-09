pub fn section_of(code: &str) -> Option<String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((idx, delim)) = trimmed
        .char_indices()
        .rev()
        .find(|&(_, ch)| ch == '-' || ch == '_' || ch.is_whitespace())
    {
        let suffix = &trimmed[idx + delim.len_utf8()..];
        if !suffix.is_empty() {
            return Some(suffix.to_uppercase());
        }
    }

    let bytes = trimmed.as_bytes();
    let mut idx = bytes.len();
    while idx > 0 && bytes[idx - 1].is_ascii_alphabetic() {
        idx -= 1;
    }
    if idx < bytes.len() {
        let prefix = trimmed[..idx].trim_end();
        if prefix.as_bytes().last().is_some_and(u8::is_ascii_digit) {
            return Some(trimmed[idx..].to_uppercase());
        }
    }

    None
}

pub fn is_same_section(source_code: &str, target_code: &str) -> bool {
    let Some(source) = section_of(source_code) else {
        return false;
    };
    section_of(target_code).as_deref() == Some(source.as_str())
}
