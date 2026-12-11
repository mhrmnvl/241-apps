use crate::error::ExamError;

use super::{RAW_ROW_LIMIT, TOO_MANY_ROWS, Table};

const CSV_UNREADABLE: &str = "Berkas CSV tidak bisa dibaca";

fn has_control_characters(text: &str) -> bool {
    text.chars().any(|ch| {
        let code = u32::from(ch);
        code < 9 || (code > 13 && code < 32)
    })
}

fn detect_delimiter(text: &str) -> char {
    let first_line = text.split(['\r', '\n']).next().unwrap_or("");
    let semicolons = first_line.bytes().filter(|&b| b == b';').count();
    let commas = first_line.bytes().filter(|&b| b == b',').count();
    if semicolons > commas { ';' } else { ',' }
}

fn split_csv(text: &str, delimiter: char) -> Result<Vec<Vec<String>>, ExamError> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' && chars.peek() == Some(&'"') {
                field.push('"');
                let _ = chars.next();
            } else if ch == '"' {
                quoted = false;
            } else {
                field.push(ch);
            }
            continue;
        }
        if ch == '"' && field.is_empty() {
            quoted = true;
        } else if ch == delimiter {
            record.push(std::mem::take(&mut field));
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                let _ = chars.next();
            }
            record.push(std::mem::take(&mut field));
            records.push(std::mem::take(&mut record));
            if records.len() > RAW_ROW_LIMIT {
                return Err(ExamError::bad_request(TOO_MANY_ROWS));
            }
        } else {
            field.push(ch);
        }
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
        if records.len() > RAW_ROW_LIMIT {
            return Err(ExamError::bad_request(TOO_MANY_ROWS));
        }
    }
    Ok(records)
}

pub(super) struct CsvTable {
    records: Vec<Vec<String>>,
}

impl Table for CsvTable {
    fn row_count(&self) -> usize {
        self.records.len()
    }

    fn cell(&self, row: usize, column: usize) -> String {
        self.records
            .get(row.saturating_sub(1))
            .and_then(|r| r.get(column.saturating_sub(1)))
            .map_or_else(String::new, |s| s.trim().to_owned())
    }
}

pub(super) fn read_csv(bytes: &[u8]) -> Result<CsvTable, ExamError> {
    let raw = std::str::from_utf8(bytes).map_err(|_| ExamError::bad_request(CSV_UNREADABLE))?;
    if has_control_characters(raw) {
        return Err(ExamError::bad_request(CSV_UNREADABLE));
    }
    let text = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let delimiter = detect_delimiter(text);
    let records = split_csv(text, delimiter)?;
    Ok(CsvTable { records })
}
