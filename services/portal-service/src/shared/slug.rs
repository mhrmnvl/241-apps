use std::collections::HashSet;

use platform_core::error::AppError;

pub const MAX_SLUG_LEN: usize = 220;
pub const DEFAULT_PLAIN_SUMMARY_LIMIT: usize = 160;

fn fold_latin(ch: char) -> &'static str {
    match ch {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => "a",
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => "e",
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => "i",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => "o",
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => "u",
        'ñ' | 'Ñ' => "n",
        'ç' | 'Ç' => "c",
        'ý' | 'ÿ' | 'Ý' | 'Ÿ' => "y",
        'š' | 'Š' => "s",
        'ž' | 'Ž' => "z",
        'đ' | 'Đ' => "d",
        'ł' | 'Ł' => "l",
        'ß' => "ss",
        'æ' | 'Æ' => "ae",
        'œ' | 'Œ' => "oe",
        _ => "",
    }
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{FE20}'..='\u{FE2F}'
    )
}

pub fn to_slug(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_SLUG_LEN));
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            continue;
        }
        if is_combining_mark(ch) {
            continue;
        }
        let folded = fold_latin(ch);
        if !folded.is_empty() {
            out.push_str(folded);
            continue;
        }
        if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-');
    let capped = trimmed.get(..MAX_SLUG_LEN).unwrap_or(trimmed);
    capped.trim_end_matches('-').to_owned()
}

pub fn explicit_slug(raw: &str, max: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > max {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "slug")
            .with("max", max));
    }
    let slug = to_slug(trimmed);
    if slug.is_empty() || slug.len() > max {
        return Err(AppError::bad_request("INVALID_SLUG"));
    }
    Ok(slug)
}

pub fn to_unique_slug(base_input: &str, taken: &[String]) -> Result<String, AppError> {
    let base = to_slug(base_input);
    if base.is_empty() {
        return Err(AppError::bad_request("INVALID_SLUG"));
    }
    let taken_set: HashSet<&str> = taken.iter().map(String::as_str).collect();
    if !taken_set.contains(base.as_str()) {
        return Ok(base);
    }
    let mut n = 2_usize;
    loop {
        let suffix = format!("-{n}");
        let max_prefix = MAX_SLUG_LEN.saturating_sub(suffix.len());
        let raw_prefix = base.get(..max_prefix).unwrap_or(&base);
        let clean_prefix = raw_prefix.trim_end_matches('-');
        let candidate = if clean_prefix.is_empty() {
            n.to_string()
        } else {
            format!("{clean_prefix}{suffix}")
        };
        if !taken_set.contains(candidate.as_str()) {
            return Ok(candidate);
        }
        n = n.saturating_add(1);
    }
}

fn strip_tags(raw: &str) -> String {
    let mut stripped = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => {
                if !in_tag {
                    stripped.push(' ');
                    in_tag = true;
                }
            }
            '>' => in_tag = false,
            _ if !in_tag => stripped.push(ch),
            _ => {}
        }
    }
    stripped
}

fn replace_nbsp_and_collapse(input: &str) -> String {
    let replaced = replace_ascii_case_insensitive(input, "&nbsp;", " ");
    let mut out = String::with_capacity(replaced.len());
    for word in replaced.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

fn replace_ascii_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    let lower = haystack.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(haystack.len());
    let mut cursor = 0;
    while let Some(rel) = lower.get(cursor..).and_then(|s| s.find(&needle_lower)) {
        let match_start = cursor + rel;
        if let Some(chunk) = haystack.get(cursor..match_start) {
            out.push_str(chunk);
        }
        out.push_str(replacement);
        cursor = match_start + needle.len();
    }
    if let Some(tail) = haystack.get(cursor..) {
        out.push_str(tail);
    }
    out
}

pub fn to_plain_summary(html: Option<&str>, max_len: usize) -> String {
    let Some(raw) = html else {
        return String::new();
    };
    let plain = replace_nbsp_and_collapse(&strip_tags(raw));
    if max_len == 0 || plain.is_empty() {
        return String::new();
    }
    if plain.chars().count() <= max_len {
        return plain;
    }
    if max_len == 1 {
        return "…".to_owned();
    }
    let budget = max_len - 1;
    let head: String = plain.chars().take(budget).collect();
    if plain.chars().nth(budget) == Some(' ') {
        return format!("{head}…");
    }
    if let Some(space_idx) = head.rfind(' ')
        && space_idx > 0
        && let Some(cut) = head.get(..space_idx)
    {
        return format!("{cut}…");
    }
    format!("{head}…")
}
