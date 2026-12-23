use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use platform_core::error::AppError;
use platform_core::time::{excel_days_to_iso_date, excel_serial_to_iso_date};

use crate::shared::date::require_date;
use platform_core::password::random_password;

pub const MAX_IMPORT_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_IMPORT_ROWS: usize = 1_000;

const ZIP_MAGIC: &[u8; 4] = b"PK\x03\x04";
const EMPTY_SHEET_MESSAGE: &str = "Berkas Excel kosong atau tidak memiliki baris data";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedEmployeeRow {
    pub username: String,
    pub password: String,
    pub name: String,
    pub nik: String,
    pub gender: Option<String>,
    pub birth_place: String,
    pub birth_date: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_code: String,
}

pub fn parse_employees_xlsx(bytes: &[u8]) -> Result<Vec<ParsedEmployeeRow>, AppError> {
    validate_upload_bytes(bytes)?;
    let mut workbook = Xlsx::new(Cursor::new(bytes)).map_err(|_| invalid_excel())?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(empty_sheet_err)?
        .map_err(|_| invalid_excel())?;
    let mut row_iter = range.rows();
    let header_row = match range.start() {
        Some((0, _)) => row_iter.next().ok_or_else(empty_sheet_err)?,
        _ => return Err(empty_sheet_err()),
    };
    let headers = build_headers(header_row);
    if headers.is_empty() {
        return Err(empty_sheet_err());
    }
    collect_rows(row_iter, &headers)
}

fn empty_sheet_err() -> AppError {
    AppError::bad_request(EMPTY_SHEET_MESSAGE)
}

fn invalid_excel() -> AppError {
    AppError::bad_request_code(
        "INVALID_EXCEL_FILE",
        "Berkas Excel tidak dapat dibaca. Unggah berkas .xlsx yang valid.",
    )
}

fn validate_upload_bytes(bytes: &[u8]) -> Result<(), AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request_code(
            "EMPTY_FILE",
            "Berkas Excel kosong",
        ));
    }
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran berkas Excel melebihi batas 5 MB",
        ));
    }
    if !bytes.starts_with(ZIP_MAGIC) {
        return Err(AppError::bad_request_code(
            "INVALID_EXCEL_FILE",
            "Berkas Excel tidak dapat dibaca. Unggah berkas .xlsx yang valid.",
        ));
    }
    Ok(())
}

fn collect_rows<'a>(
    row_iter: impl Iterator<Item = &'a [Data]>,
    headers: &[(String, usize)],
) -> Result<Vec<ParsedEmployeeRow>, AppError> {
    let mut parsed = Vec::new();
    for row in row_iter {
        if row.iter().all(is_blank_cell) {
            continue;
        }
        if parsed.len() >= MAX_IMPORT_ROWS {
            return Err(AppError::bad_request_code(
                "TOO_MANY_ROWS",
                format!("Berkas Excel melebihi batas {MAX_IMPORT_ROWS} baris"),
            ));
        }
        parsed.push(map_row(row, headers));
    }
    if parsed.is_empty() {
        return Err(empty_sheet_err());
    }
    Ok(parsed)
}

fn build_headers(header_row: &[Data]) -> Vec<(String, usize)> {
    header_row
        .iter()
        .enumerate()
        .filter_map(|(idx, cell)| {
            let text = cell_to_string(cell);
            (!text.is_empty()).then_some((text, idx))
        })
        .collect()
}

fn is_blank_cell(cell: &Data) -> bool {
    matches!(cell, Data::Empty) || matches!(cell, Data::String(text) if text.trim().is_empty())
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::String(text) | Data::DateTimeIso(text) | Data::DurationIso(text) => {
            text.trim().to_owned()
        }
        Data::Int(v) => v.to_string(),
        Data::Float(v) => v.to_string(),
        Data::Bool(v) => v.to_string(),
        Data::DateTime(dt) => excel_serial_to_iso_date(dt.as_f64()).unwrap_or_default(),
        Data::Empty | Data::Error(_) => String::new(),
    }
}

fn cell_to_date_string(cell: &Data) -> String {
    match cell {
        Data::DateTime(dt) => excel_serial_to_iso_date(dt.as_f64()).unwrap_or_default(),
        Data::DateTimeIso(text) => {
            require_date(text).map_or_else(|_| text.trim().to_owned(), |d| d.to_string())
        }
        Data::Int(v) => excel_days_to_iso_date(*v).unwrap_or_else(|| v.to_string()),
        Data::Float(v) => excel_serial_to_iso_date(*v).unwrap_or_else(|| v.to_string()),
        _ => cell_to_string(cell),
    }
}

fn find_cell<'a>(
    row: &'a [Data],
    headers: &[(String, usize)],
    aliases: &[&str],
) -> Option<&'a Data> {
    for alias in aliases {
        for (header, col) in headers {
            if header.eq_ignore_ascii_case(alias)
                && let Some(cell) = row.get(*col)
                && (alias.eq_ignore_ascii_case("password") || !is_blank_cell(cell))
            {
                return Some(cell);
            }
        }
    }
    None
}

fn pick_str(row: &[Data], headers: &[(String, usize)], aliases: &[&str]) -> String {
    find_cell(row, headers, aliases).map_or_default(cell_to_string)
}

fn pick_opt(row: &[Data], headers: &[(String, usize)], aliases: &[&str]) -> Option<String> {
    let value = pick_str(row, headers, aliases);
    (!value.is_empty()).then_some(value)
}

fn normalize_gender(raw: &str) -> Option<String> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "" => None,
        "L" => Some("MALE".to_owned()),
        "P" => Some("FEMALE".to_owned()),
        other => Some(other.to_owned()),
    }
}

fn map_row(row: &[Data], headers: &[(String, usize)]) -> ParsedEmployeeRow {
    let nip = pick_opt(row, headers, &["nip"]);
    let nuptk = pick_opt(row, headers, &["nuptk"]);
    let nik = pick_str(row, headers, &["nik"]);
    let username = pick_opt(row, headers, &["username"])
        .or_else(|| nip.clone())
        .or_else(|| nuptk.clone())
        .unwrap_or_else(|| nik.clone());
    let password = match find_cell(row, headers, &["password"]) {
        Some(Data::String(value)) if !value.is_empty() => value.clone(),
        _ => pick_opt(row, headers, &["password"]).unwrap_or_else(|| {
            platform_core::password_policy::generate_password(Some(&username), random_password)
        }),
    };
    let birth_date = find_cell(row, headers, &["tanggal lahir", "birthdate"])
        .map_or_default(cell_to_date_string);
    let status_aliases = &[
        "status kepegawaian",
        "employmenttypecode",
        "employmentstatus",
    ];

    ParsedEmployeeRow {
        username,
        password,
        name: pick_str(row, headers, &["nama", "name"]),
        nik,
        gender: normalize_gender(&pick_str(row, headers, &["jenis kelamin", "gender"])),
        birth_place: pick_str(row, headers, &["tempat lahir", "birthplace"]),
        birth_date,
        email: pick_opt(row, headers, &["email"]),
        phone: pick_opt(row, headers, &["telepon", "phone"]),
        nip,
        nuptk,
        employment_type_code: pick_str(row, headers, status_aliases),
    }
}
