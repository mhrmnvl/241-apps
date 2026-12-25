use std::collections::HashMap;

use calamine::{Data, DataType};
use platform_core::error::AppError;
use platform_core::spreadsheet::read_first_sheet;
use platform_core::time::excel_serial_to_iso_date;

use super::{MAX_IMPORT_FILE_BYTES, MAX_IMPORT_ROWS, ParsedStudentRow};
use crate::shared::date::require_date;
use platform_core::password::random_password;

pub fn parse_students_xlsx(bytes: &[u8]) -> Result<Vec<ParsedStudentRow>, AppError> {
    let rows = read_first_sheet(bytes, MAX_IMPORT_FILE_BYTES, MAX_IMPORT_ROWS)?;
    let headers = rows
        .first()
        .map_or_default(|header_row| build_header_map(header_row));
    Ok(rows
        .iter()
        .skip(1)
        .map(|row| map_row(row, &headers))
        .collect())
}

fn build_header_map(header_row: &[Data]) -> HashMap<String, usize> {
    let mut headers = HashMap::new();
    for (idx, cell) in header_row.iter().enumerate() {
        let key = cell_to_string(cell);
        if !key.is_empty() {
            headers.entry(key).or_insert(idx);
        }
    }
    headers
}

fn map_row(row: &[Data], headers: &HashMap<String, usize>) -> ParsedStudentRow {
    let nis = pick_str(row, headers, &["NIS", "nis"]);
    let raw_username = pick_str(row, headers, &["Username", "username"]);
    let username = if raw_username.is_empty() {
        nis.clone()
    } else {
        raw_username
    };
    let raw_password = match pick_cell(row, headers, &["Password", "password"]) {
        Some(Data::String(value)) => value.clone(),
        other => other.map_or_default(cell_to_string),
    };
    let password = if raw_password.is_empty() {
        platform_core::password_policy::generate_password(Some(&username), random_password)
    } else {
        raw_password
    };
    ParsedStudentRow {
        username,
        password,
        name: pick_str(row, headers, &["Nama", "Name", "name"]),
        nik: pick_str(row, headers, &["NIK", "nik"]),
        gender: normalize_gender(&pick_str(
            row,
            headers,
            &["Jenis Kelamin", "Gender", "gender"],
        )),
        birth_place: pick_str(row, headers, &["Tempat Lahir", "Birth Place", "birthPlace"]),
        birth_date: pick_str(row, headers, &["Tanggal Lahir", "Birth Date", "birthDate"]),
        email: non_empty(pick_str(row, headers, &["Email", "email"])),
        phone: non_empty(pick_str(row, headers, &["Telepon", "Phone", "phone"])),
        grade: pick_cell(row, headers, &["Tingkat", "Level", "grade"]).and_then(cell_to_grade),
        classroom_code: non_empty(pick_str(
            row,
            headers,
            &[
                "Kelas",
                "Classroom Code",
                "classroomCode",
                "Rombel",
                "Rombongan Belajar",
            ],
        )),
        nis,
        nisn: pick_str(row, headers, &["NISN", "nisn"]),
    }
}

fn pick_cell<'a>(
    row: &'a [Data],
    headers: &HashMap<String, usize>,
    aliases: &[&str],
) -> Option<&'a Data> {
    aliases.iter().find_map(|alias| {
        headers
            .get(*alias)
            .and_then(|&idx| row.get(idx))
            .filter(|cell| !cell.is_empty())
    })
}

fn pick_str(row: &[Data], headers: &HashMap<String, usize>, aliases: &[&str]) -> String {
    pick_cell(row, headers, aliases).map_or_default(cell_to_string)
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::String(value) => value.trim().to_owned(),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => format_float(*value),
        Data::DateTime(dt) => excel_serial_to_iso_date(dt.as_f64()).unwrap_or_default(),
        Data::DateTimeIso(value) => {
            require_date(value).map_or_else(|_| value.trim().to_owned(), |date| date.to_string())
        }
        Data::Bool(_) | Data::Error(_) | Data::DurationIso(_) | Data::Empty => String::new(),
    }
}

fn format_float(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn cell_to_grade(cell: &Data) -> Option<i32> {
    match cell {
        Data::Int(value) => i32::try_from(*value).ok().filter(|&level| level != 0),
        Data::Float(value) => (value.is_finite() && value.fract() == 0.0)
            .then(|| format!("{value:.0}").parse::<i32>().ok())
            .flatten()
            .filter(|&level| level != 0),
        Data::String(value) => value.trim().parse::<i32>().ok().filter(|&level| level != 0),
        _ => None,
    }
}

fn normalize_gender(raw: &str) -> Option<String> {
    let upper = raw.trim().to_uppercase();
    match upper.as_str() {
        "" => None,
        "L" => Some("MALE".to_owned()),
        "P" => Some("FEMALE".to_owned()),
        _ => Some(upper),
    }
}

fn non_empty(value: String) -> Option<String> {
    if value.is_empty() { None } else { Some(value) }
}
