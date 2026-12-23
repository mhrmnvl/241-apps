pub(crate) fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

fn decode_entity(body: &str) -> Option<char> {
    match body {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let code = if let Some(hex) = body.strip_prefix("#x") {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                body.strip_prefix('#')?.parse::<u32>().ok()?
            };
            char::from_u32(code)
        }
    }
}

pub(crate) fn unescape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after_amp = &rest[amp + 1..];
        if let Some(semi) = after_amp.find(';')
            && let Some(ch) = decode_entity(&after_amp[..semi])
        {
            out.push(ch);
            rest = &after_amp[semi + 1..];
            continue;
        }
        out.push('&');
        rest = after_amp;
    }
    out.push_str(rest);
    out
}

fn find_attr_by(attrs: &str, matches: impl Fn(&str) -> bool) -> Option<&str> {
    let mut rest = attrs;
    while let Some(eq) = rest.find('=') {
        let key_part = rest[..eq].trim_end();
        let key = key_part
            .rsplit(|ch: char| ch.is_ascii_whitespace())
            .next()
            .unwrap_or("");
        let after_eq = rest[eq + 1..].trim_start();
        let quote = *after_eq.as_bytes().first()?;
        if quote != b'"' && quote != b'\'' {
            rest = after_eq;
            continue;
        }
        let body = &after_eq[1..];
        let close = body.find(char::from(quote))?;
        if matches(key) {
            return Some(&body[..close]);
        }
        rest = &body[close + 1..];
    }
    None
}

pub(crate) fn read_attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    find_attr_by(attrs, |key| key == name)
}

fn is_valid_xml_prefix(prefix: &str) -> bool {
    let mut bytes = prefix.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

pub(crate) fn read_prefixed_attr<'a>(attrs: &'a str, suffix: &str) -> Option<&'a str> {
    find_attr_by(attrs, |key| {
        key.strip_suffix(suffix).is_some_and(is_valid_xml_prefix)
    })
}

pub(crate) fn find_tag_start(xml: &str, tag_name: &str, from: usize) -> Option<usize> {
    let pattern = format!("<{tag_name}");
    let mut offset = from;
    while let Some(rel) = xml[offset..].find(&pattern) {
        let start = offset + rel;
        let next_pos = start + pattern.len();
        let boundary = xml
            .as_bytes()
            .get(next_pos)
            .is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'>' | b'/'));
        if boundary {
            return Some(start);
        }
        offset = next_pos;
    }
    None
}

pub(crate) fn extract_tag_content<'a>(xml: &'a str, tag_name: &str) -> Option<&'a str> {
    let start = find_tag_start(xml, tag_name, 0)?;
    let gt = start + xml[start..].find('>')?;
    if gt > start && xml.as_bytes()[gt - 1] == b'/' {
        return Some("");
    }
    let close_tag = format!("</{tag_name}>");
    let close = gt + 1 + xml[gt + 1..].find(&close_tag)?;
    Some(&xml[gt + 1..close])
}

pub(crate) fn extract_text_runs(xml: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(start) = find_tag_start(xml, "t", cursor) {
        let Some(gt_rel) = xml[start..].find('>') else {
            break;
        };
        let gt = start + gt_rel;
        if gt > start && xml.as_bytes()[gt - 1] == b'/' {
            cursor = gt + 1;
            continue;
        }
        let Some(close_rel) = xml[gt + 1..].find("</t>") else {
            break;
        };
        let close = gt + 1 + close_rel;
        out.push_str(&unescape_xml(&xml[gt + 1..close]));
        cursor = close + 4;
    }
    out
}

pub(crate) fn strip_tag_all(xml: &str, tag_name: &str) -> String {
    let close_tag = format!("</{tag_name}>");
    let mut out = String::with_capacity(xml.len());
    let mut cursor = 0;
    while let Some(start) = find_tag_start(xml, tag_name, cursor) {
        out.push_str(&xml[cursor..start]);
        let Some(gt_rel) = xml[start..].find('>') else {
            return out;
        };
        let gt = start + gt_rel;
        if gt > start && xml.as_bytes()[gt - 1] == b'/' {
            cursor = gt + 1;
            continue;
        }
        let Some(close_rel) = xml[gt + 1..].find(&close_tag) else {
            return out;
        };
        cursor = gt + 1 + close_rel + close_tag.len();
    }
    out.push_str(&xml[cursor..]);
    out
}
