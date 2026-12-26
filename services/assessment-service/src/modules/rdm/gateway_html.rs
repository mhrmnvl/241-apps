#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginPageFields {
    pub csrf_token: String,
    pub academic_year: String,
    pub semester: String,
}

fn find_tags<'a>(html: &'a str, tag_name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let needle = format!("<{tag_name}");
    let bytes = html.as_bytes();
    let mut pos = 0;
    while let Some(rel) = html[pos..].find(&needle) {
        let start = pos + rel;
        let after = start + needle.len();
        let valid_boundary = bytes
            .get(after)
            .is_some_and(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/');
        if valid_boundary && let Some(end_rel) = html[after..].find('>') {
            let end = after + end_rel + 1;
            out.push(&html[start..end]);
            pos = end;
            continue;
        }
        pos = after;
    }
    out
}

fn extract_attr<'a>(tag: &'a str, attr_name: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let mut pos = 0;
    while let Some(rel) = tag[pos..].find(attr_name) {
        let start = pos + rel;
        let before_ok = start > 0 && bytes[start - 1].is_ascii_whitespace();
        let after = start + attr_name.len();
        if before_ok {
            let rest = tag[after..].trim_start();
            if let Some(after_eq) = rest.strip_prefix('=') {
                let val_rest = after_eq.trim_start();
                if let Some(quoted) = val_rest.strip_prefix('"')
                    && let Some(end_quote) = quoted.find('"')
                {
                    return Some(&quoted[..end_quote]);
                }
            }
        }
        pos = after;
    }
    None
}

fn has_selected_attr(tag: &str) -> bool {
    let bytes = tag.as_bytes();
    let needle = "selected";
    let mut pos = 0;
    while let Some(rel) = tag[pos..].find(needle) {
        let start = pos + rel;
        let before_ok = start > 0 && bytes[start - 1].is_ascii_whitespace();
        let after = start + needle.len();
        let after_ok = bytes
            .get(after)
            .is_some_and(|b| b.is_ascii_whitespace() || matches!(*b, b'>' | b'/' | b'='));
        if before_ok && after_ok {
            return true;
        }
        pos = after;
    }
    false
}

fn selected_option(html: &str, select_name: &str) -> String {
    let mut pos = 0;
    while let Some(rel) = html[pos..].find("<select") {
        let start = pos + rel;
        let Some(open_end_rel) = html[start..].find('>') else {
            break;
        };
        let open_end = start + open_end_rel + 1;
        let open_tag = &html[start..open_end];
        if extract_attr(open_tag, "name") == Some(select_name) {
            let body = match html[open_end..].find("</select>") {
                Some(close_rel) => &html[open_end..open_end + close_rel],
                None => &html[open_end..],
            };
            if let Some(opt) = find_tags(body, "option")
                .into_iter()
                .find(|tag| has_selected_attr(tag))
            {
                return extract_attr(opt, "value").unwrap_or("").to_owned();
            }
            return String::new();
        }
        pos = open_end;
    }
    String::new()
}

pub fn parse_login_page(html: &str) -> Option<LoginPageFields> {
    let csrf = find_tags(html, "input")
        .into_iter()
        .find(|tag| extract_attr(tag, "name") == Some("csrf_token"))
        .and_then(|tag| extract_attr(tag, "value"))
        .filter(|val| !val.is_empty())?;
    Some(LoginPageFields {
        csrf_token: csrf.to_owned(),
        academic_year: selected_option(html, "tahunajaran"),
        semester: selected_option(html, "semester"),
    })
}
