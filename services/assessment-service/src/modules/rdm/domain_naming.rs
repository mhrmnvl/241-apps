use std::fmt::Write as _;

use platform_core::error::Refusal;

use super::domain::RdmKind;

fn sanitize_file_segment(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if (ch as u32) < 0x20
                || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            {
                '-'
            } else {
                ch
            }
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

pub(super) fn build_workbook_file_name(
    kind: RdmKind,
    classroom_code: &str,
    subject_name: &str,
) -> String {
    let prefix = match kind {
        RdmKind::Sas => "Nilai SAS",
        RdmKind::Sumatif => "Nilai Sumatif",
    };
    let safe_classroom = sanitize_file_segment(classroom_code);
    let safe_subject = sanitize_file_segment(subject_name);
    format!("{prefix}-{safe_classroom}-{safe_subject}.xlsx")
}

pub fn has_xlsx_extension(name: &str) -> bool {
    name.as_bytes()
        .last_chunk::<5>()
        .is_some_and(|tail| tail.eq_ignore_ascii_case(b".xlsx"))
}

pub fn build_filled_file_name(original_name: &str) -> String {
    let base = if has_xlsx_extension(original_name) {
        original_name
            .get(..original_name.len() - 5)
            .unwrap_or(original_name)
    } else {
        original_name
    };
    format!("{base} - terisi.xlsx")
}

fn is_rfc5987_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~')
}

pub(super) fn content_disposition_attachment(filename: &str) -> String {
    let fallback: String = filename
        .chars()
        .map(|ch| {
            if ch.is_ascii()
                && (ch as u32) >= 0x20
                && (ch as u32) <= 0x7e
                && ch != '"'
                && ch != '\\'
            {
                ch
            } else {
                '_'
            }
        })
        .collect();
    let mut encoded = String::with_capacity(filename.len() * 2);
    for byte in filename.as_bytes() {
        if is_rfc5987_unreserved(*byte) {
            encoded.push(char::from(*byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}

pub(super) fn build_class_subject_warning(
    e2: Option<&str>,
    classroom_code: &str,
    classroom_name: Option<&str>,
    subject_name: &str,
) -> Option<Refusal> {
    let actual = e2.map_or_default(str::trim);
    let code = classroom_code.trim();
    let name = classroom_name.map_or_default(str::trim);
    let subject = subject_name.trim();

    let expected_by_code = format!("{code}/{subject}");
    let expected_by_name = if name.is_empty() {
        None
    } else {
        Some(format!("{name}/{subject}"))
    };

    let actual_lower = actual.to_lowercase();
    let matches_code = actual_lower == expected_by_code.to_lowercase();
    let matches_name = expected_by_name
        .as_ref()
        .is_some_and(|exp| actual_lower == exp.to_lowercase());
    if matches_code || matches_name {
        return None;
    }

    let expected_label = if code.is_empty() {
        expected_by_name.unwrap_or_default()
    } else {
        expected_by_code
    };
    let shown_actual = if actual.is_empty() { "-" } else { actual };
    Some(
        Refusal::new("CLASS_SUBJECT_MISMATCH")
            .with("inFile", shown_actual)
            .with("selected", expected_label),
    )
}
