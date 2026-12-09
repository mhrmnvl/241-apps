use std::fmt::Display;

use chrono::NaiveDate;
use platform_core::error::AppError;
use rust_xlsxwriter::{DataValidation, Formula, Workbook, Worksheet};

const EXPORT_SHEET_NAME: &str = "Employees";
const TEMPLATE_SHEET_NAME: &str = "Template Import Pegawai";
const REFERENCE_SHEET_NAME: &str = "Referensi";
const COLUMN_WIDTH: f64 = 20.0;
const VALIDATION_START_ROW: u32 = 1;
const VALIDATION_END_ROW: u32 = 999;

const EXPORT_HEADERS: [&str; 13] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Jabatan",
    "Identifier",
    "Status",
];

const TEMPLATE_HEADERS: [&str; 12] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Identifier",
    "Password",
];

const DEFAULT_EMPLOYMENT_CODES: [&str; 6] = ["PNS", "PPPK", "GTY", "GTT", "PTY", "PTT"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeeExportRow {
    pub name: String,
    pub nik: String,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_name: String,
    pub gender: Option<String>,
    pub birth_place: String,
    pub birth_date: Option<NaiveDate>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub primary_position: Option<String>,
    pub identifier: String,
    pub is_active: bool,
}

pub fn build_employees_export(rows: &[EmployeeExportRow]) -> Result<Vec<u8>, AppError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(EXPORT_SHEET_NAME).map_err(xlsx_err)?;
    write_headers(sheet, &EXPORT_HEADERS)?;

    for (idx, row) in rows.iter().enumerate() {
        let excel_row = u32::try_from(idx + 1).map_err(xlsx_err)?;
        write_export_row(sheet, excel_row, row)?;
    }

    workbook.save_to_buffer().map_err(xlsx_err)
}

pub fn build_import_template(active_codes: &[String]) -> Result<Vec<u8>, AppError> {
    let cleaned: Vec<&str> = active_codes
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .collect();
    let codes: &[&str] = if cleaned.is_empty() {
        &DEFAULT_EMPLOYMENT_CODES
    } else {
        &cleaned
    };

    let mut workbook = Workbook::new();
    populate_template_sheet(workbook.add_worksheet(), codes)?;
    populate_reference_sheet(workbook.add_worksheet(), codes)?;
    workbook.save_to_buffer().map_err(xlsx_err)
}

fn populate_template_sheet(sheet: &mut Worksheet, codes: &[&str]) -> Result<(), AppError> {
    sheet.set_name(TEMPLATE_SHEET_NAME).map_err(xlsx_err)?;
    write_headers(sheet, &TEMPLATE_HEADERS)?;

    let sample_code = codes.first().copied().unwrap_or("PNS");
    sheet.write_string(1, 4, sample_code).map_err(xlsx_err)?;
    sheet.write_string(1, 5, "L").map_err(xlsx_err)?;
    sheet.write_string(1, 7, "1990-01-01").map_err(xlsx_err)?;

    let emp_formula = format!("={REFERENCE_SHEET_NAME}!$A$1:$A${}", codes.len());
    add_list_validation(
        sheet,
        4,
        &emp_formula,
        "Pilih status kepegawaian yang aktif.",
    )?;
    let gender_formula = format!("={REFERENCE_SHEET_NAME}!$B$1:$B$2");
    add_list_validation(
        sheet,
        5,
        &gender_formula,
        "Silakan pilih L (Laki-laki) atau P (Perempuan).",
    )?;
    Ok(())
}

fn populate_reference_sheet(sheet: &mut Worksheet, codes: &[&str]) -> Result<(), AppError> {
    sheet.set_name(REFERENCE_SHEET_NAME).map_err(xlsx_err)?;
    sheet.set_hidden(true);
    for (idx, code) in codes.iter().enumerate() {
        let row_num = u32::try_from(idx).map_err(xlsx_err)?;
        sheet.write_string(row_num, 0, *code).map_err(xlsx_err)?;
    }
    sheet.write_string(0, 1, "L").map_err(xlsx_err)?;
    sheet.write_string(1, 1, "P").map_err(xlsx_err)?;
    Ok(())
}

fn write_headers(sheet: &mut Worksheet, headers: &[&str]) -> Result<(), AppError> {
    for (idx, title) in headers.iter().enumerate() {
        let col = u16::try_from(idx).map_err(xlsx_err)?;
        sheet
            .set_column_width(col, COLUMN_WIDTH)
            .map_err(xlsx_err)?;
        sheet.write_string(0, col, *title).map_err(xlsx_err)?;
    }
    Ok(())
}

fn write_export_row(
    sheet: &mut Worksheet,
    row_num: u32,
    row: &EmployeeExportRow,
) -> Result<(), AppError> {
    let birth_date = row
        .birth_date
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let status = if row.is_active { "Aktif" } else { "Nonaktif" };
    let values: [&str; 13] = [
        &row.name,
        &row.nik,
        row.nip.as_deref().unwrap_or(""),
        row.nuptk.as_deref().unwrap_or(""),
        &row.employment_type_name,
        format_export_gender(row.gender.as_deref()),
        &row.birth_place,
        &birth_date,
        row.email.as_deref().unwrap_or(""),
        row.phone.as_deref().unwrap_or(""),
        row.primary_position.as_deref().unwrap_or(""),
        &row.identifier,
        status,
    ];
    for (idx, value) in values.iter().enumerate() {
        let col = u16::try_from(idx).map_err(xlsx_err)?;
        sheet.write_string(row_num, col, *value).map_err(xlsx_err)?;
    }
    Ok(())
}

fn add_list_validation(
    sheet: &mut Worksheet,
    col: u16,
    formula: &str,
    message: &str,
) -> Result<(), AppError> {
    let validation = DataValidation::new()
        .allow_list_formula(Formula::new(formula))
        .ignore_blank(true)
        .show_error_message(true)
        .set_error_title("Pilihan Tidak Valid")
        .map_err(xlsx_err)?
        .set_error_message(message)
        .map_err(xlsx_err)?;
    sheet
        .add_data_validation(
            VALIDATION_START_ROW,
            col,
            VALIDATION_END_ROW,
            col,
            &validation,
        )
        .map_err(xlsx_err)?;
    Ok(())
}

fn format_export_gender(gender: Option<&str>) -> &'static str {
    match gender {
        Some("MALE" | "L") => "L",
        Some("FEMALE" | "P") => "P",
        _ => "",
    }
}

fn xlsx_err(err: impl Display) -> AppError {
    AppError::internal(format!("xlsx write error: {err}"))
}
