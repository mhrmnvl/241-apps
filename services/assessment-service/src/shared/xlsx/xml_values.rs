use super::xml_text::{
    extract_tag_content, extract_text_runs, find_tag_start, read_attr, strip_tag_all, unescape_xml,
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CellRawValue {
    Text(String),
    Integer(String),
    Float(f64),
    Bool(bool),
}

pub(crate) fn normalize_student_id_str(raw: &str) -> String {
    raw.trim().to_owned()
}

fn normalize_student_id_digits(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return String::new();
    }
    let stripped = trimmed.trim_start_matches('0');
    if stripped.is_empty() {
        "0".to_owned()
    } else {
        stripped.to_owned()
    }
}

fn normalize_student_id_f64(raw: f64) -> String {
    if !raw.is_finite() || raw < 0.0 || raw.fract() != 0.0 {
        return String::new();
    }
    format!("{raw:.0}")
}

pub(crate) fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(start) = find_tag_start(xml, "si", cursor) {
        let Some(gt_rel) = xml[start..].find('>') else {
            break;
        };
        let gt = start + gt_rel;
        if gt > start && xml.as_bytes()[gt - 1] == b'/' {
            out.push(String::new());
            cursor = gt + 1;
            continue;
        }
        let Some(close_rel) = xml[gt + 1..].find("</si>") else {
            break;
        };
        let close = gt + 1 + close_rel;
        let inner = &xml[gt + 1..close];
        let cleaned = strip_tag_all(&strip_tag_all(inner, "rPh"), "phoneticPr");
        out.push(extract_text_runs(&cleaned));
        cursor = close + 5;
    }
    out
}

fn parse_numeric_cell(inner_xml: &str) -> CellRawValue {
    let Some(raw) = extract_tag_content(inner_xml, "v") else {
        return CellRawValue::Text(String::new());
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return CellRawValue::Text(String::new());
    }
    if trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return CellRawValue::Integer(normalize_student_id_digits(trimmed));
    }
    match trimmed.parse::<f64>() {
        Ok(num) if num.is_finite() => CellRawValue::Float(num),
        _ => CellRawValue::Text(trimmed.to_owned()),
    }
}

pub(crate) fn read_cell_raw_value(
    attrs: &str,
    inner_xml: &str,
    shared_strings: &[String],
) -> CellRawValue {
    match read_attr(attrs, "t") {
        Some("s") => {
            let text = extract_tag_content(inner_xml, "v")
                .and_then(|v| v.trim().parse::<usize>().ok())
                .and_then(|idx| shared_strings.get(idx))
                .cloned()
                .unwrap_or_default();
            CellRawValue::Text(text)
        }
        Some("inlineStr") => {
            let text = extract_tag_content(inner_xml, "is").map_or_default(extract_text_runs);
            CellRawValue::Text(text)
        }
        Some("str") => {
            let text = extract_tag_content(inner_xml, "v").map_or_default(unescape_xml);
            CellRawValue::Text(text)
        }
        Some("b") => {
            let flag = extract_tag_content(inner_xml, "v").is_some_and(|v| v.trim() == "1");
            CellRawValue::Bool(flag)
        }
        Some("e") => {
            let err = extract_tag_content(inner_xml, "v")
                .unwrap_or("#ERROR!")
                .to_owned();
            CellRawValue::Text(err)
        }
        _ => parse_numeric_cell(inner_xml),
    }
}

pub(crate) fn read_cell_text(
    attrs: &str,
    inner_xml: &str,
    shared_strings: &[String],
) -> Option<String> {
    match read_cell_raw_value(attrs, inner_xml, shared_strings) {
        CellRawValue::Text(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        }
        CellRawValue::Integer(d) => Some(d),
        CellRawValue::Float(num) => Some(num.to_string()),
        CellRawValue::Bool(_) => None,
    }
}

pub(crate) fn read_cell_student_id(
    attrs: &str,
    inner_xml: &str,
    shared_strings: &[String],
) -> String {
    match read_cell_raw_value(attrs, inner_xml, shared_strings) {
        CellRawValue::Text(s) => normalize_student_id_str(&s),
        CellRawValue::Integer(d) => d,
        CellRawValue::Float(num) => normalize_student_id_f64(num),
        CellRawValue::Bool(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_strings_handles_self_closing_and_phonetic_runs() {
        let xml = "<sst><si><t>Pertama</t></si><si/><si xml:space=\"preserve\" />\
            <si><r><t>Ab</t></r><rPh sb=\"0\" eb=\"2\"><t>x</t></rPh><phoneticPr fontId=\"1\"/></si>\
            <si><r><t>Cd</t></r><rPh><t>y</t></rPh><r><t>Ef</t></r><phoneticPr>z</phoneticPr></si></sst>";
        assert_eq!(
            parse_shared_strings(xml),
            vec!["Pertama", "", "", "Ab", "CdEf"]
        );
    }

    #[test]
    fn preserves_18_digit_numeric_nisn_without_precision_loss() {
        let id = read_cell_student_id(" r=\"D7\"", "<v>123456789012345678</v>", &[]);
        assert_eq!(id, "123456789012345678");
        let text_id = read_cell_student_id(
            " r=\"D7\" t=\"inlineStr\"",
            "<is><t>0143909888</t></is>",
            &[],
        );
        assert_eq!(text_id, "0143909888");
    }

    #[test]
    fn large_numbers_keep_every_digit_of_an_id() {
        assert_eq!(normalize_student_id_f64(260_002.0), "260002");
        assert_eq!(normalize_student_id_f64(1e21), "1000000000000000000000");
    }
}
