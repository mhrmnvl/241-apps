use platform_core::error::AppError;
use rust_xlsxwriter::{DataValidation, Formula, Workbook, Worksheet, XlsxError};

use super::{EXPORT_HEADERS, ExportStudentRow, TEMPLATE_HEADERS};

const COLUMN_WIDTH: f64 = 20.0;
const VALIDATION_FIRST_ROW: u32 = 1;
const VALIDATION_LAST_ROW: u32 = 999;
const DEFAULT_LEVELS: [i32; 3] = [7, 8, 9];
const EXPORT_SHEET_NAME: &str = "Data Siswa";
const TEMPLATE_SHEET_NAME: &str = "Template Import Siswa";
const REFERENCE_SHEET_NAME: &str = "Referensi";

pub fn build_students_export(rows: &[ExportStudentRow]) -> Result<Vec<u8>, AppError> {
    build_students_export_inner(rows)
        .map_err(|err| AppError::internal(format!("excel export failed: {err}")))
}

pub fn build_import_template(
    active_levels: &[i32],
    active_classrooms: &[String],
) -> Result<Vec<u8>, AppError> {
    build_import_template_inner(active_levels, active_classrooms)
        .map_err(|err| AppError::internal(format!("excel template failed: {err}")))
}

fn build_students_export_inner(rows: &[ExportStudentRow]) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name(EXPORT_SHEET_NAME)?;
    write_headers(sheet, &EXPORT_HEADERS)?;
    for (idx, row) in rows.iter().enumerate() {
        let excel_row = u32::try_from(idx + 1).map_err(|_| XlsxError::RowColumnLimitError)?;
        write_export_row(sheet, excel_row, row)?;
    }
    workbook.save_to_buffer()
}

fn write_export_row(
    sheet: &mut Worksheet,
    row_idx: u32,
    row: &ExportStudentRow,
) -> Result<(), XlsxError> {
    let grade = row
        .grade_level
        .map(|level| level.to_string())
        .unwrap_or_default();
    let values = [
        row.nis.as_str(),
        row.nisn.as_str(),
        row.name.as_str(),
        row.nik.as_str(),
        format_export_gender(row.gender.as_deref()),
        row.birth_place.as_str(),
        row.birth_date.as_str(),
        row.email.as_deref().unwrap_or(""),
        row.phone.as_deref().unwrap_or(""),
        grade.as_str(),
        row.classroom_code.as_deref().unwrap_or(""),
        row.status.as_str(),
        row.identifier.as_str(),
        if row.is_active { "Aktif" } else { "Nonaktif" },
    ];
    for (col_idx, value) in values.iter().enumerate() {
        let col = u16::try_from(col_idx).map_err(|_| XlsxError::RowColumnLimitError)?;
        sheet.write_string(row_idx, col, *value)?;
    }
    Ok(())
}

fn build_import_template_inner(
    active_levels: &[i32],
    active_classrooms: &[String],
) -> Result<Vec<u8>, XlsxError> {
    let levels = if active_levels.is_empty() {
        DEFAULT_LEVELS.as_slice()
    } else {
        active_levels
    };
    let mut workbook = Workbook::new();
    let main_sheet = workbook.add_worksheet().set_name(TEMPLATE_SHEET_NAME)?;
    write_headers(main_sheet, &TEMPLATE_HEADERS)?;
    write_template_sample_row(
        main_sheet,
        levels[0],
        active_classrooms.first().map(String::as_str),
    )?;
    apply_template_validations(main_sheet, levels.len(), active_classrooms.len())?;
    write_reference_sheet(&mut workbook, levels, active_classrooms)?;
    workbook.save_to_buffer()
}

fn write_headers(sheet: &mut Worksheet, headers: &[&str]) -> Result<(), XlsxError> {
    for (col_idx, header) in headers.iter().enumerate() {
        let col = u16::try_from(col_idx).map_err(|_| XlsxError::RowColumnLimitError)?;
        sheet.set_column_width(col, COLUMN_WIDTH)?;
        sheet.write_string(0, col, *header)?;
    }
    Ok(())
}

fn write_template_sample_row(
    sheet: &mut Worksheet,
    sample_level: i32,
    sample_classroom: Option<&str>,
) -> Result<(), XlsxError> {
    sheet.write_string(1, 4, "L")?;
    sheet.write_string(1, 6, "2010-01-01")?;
    sheet.write_number(1, 9, f64::from(sample_level))?;
    sheet.write_string(1, 10, sample_classroom.unwrap_or(""))?;
    Ok(())
}

fn apply_template_validations(
    sheet: &mut Worksheet,
    level_count: usize,
    classroom_count: usize,
) -> Result<(), XlsxError> {
    add_list_validation(
        sheet,
        4,
        "=Referensi!$A$1:$A$2",
        "Pilihan Tidak Valid",
        "Silakan pilih L (Laki-laki) atau P (Perempuan).",
    )?;
    let level_formula = format!("=Referensi!$B$1:$B${level_count}");
    add_list_validation(
        sheet,
        9,
        &level_formula,
        "Tingkat Tidak Valid",
        "Pilih tingkat sekolah yang aktif.",
    )?;
    if classroom_count > 0 {
        let classroom_formula = format!("=Referensi!$C$1:$C${classroom_count}");
        add_list_validation(
            sheet,
            10,
            &classroom_formula,
            "Kelas Tidak Valid",
            "Pilih kode kelas yang aktif.",
        )?;
    }
    Ok(())
}

fn add_list_validation(
    sheet: &mut Worksheet,
    col: u16,
    formula: &str,
    error_title: &str,
    error_message: &str,
) -> Result<(), XlsxError> {
    let validation = DataValidation::new()
        .allow_list_formula(Formula::new(formula))
        .ignore_blank(true)
        .set_error_title(error_title)?
        .set_error_message(error_message)?;
    sheet.add_data_validation(
        VALIDATION_FIRST_ROW,
        col,
        VALIDATION_LAST_ROW,
        col,
        &validation,
    )?;
    Ok(())
}

fn write_reference_sheet(
    workbook: &mut Workbook,
    levels: &[i32],
    classrooms: &[String],
) -> Result<(), XlsxError> {
    let sheet = workbook.add_worksheet().set_name(REFERENCE_SHEET_NAME)?;
    sheet.set_hidden(true);
    sheet.write_string(0, 0, "L")?;
    sheet.write_string(1, 0, "P")?;
    for (idx, level) in levels.iter().enumerate() {
        let row = u32::try_from(idx).map_err(|_| XlsxError::RowColumnLimitError)?;
        sheet.write_number(row, 1, f64::from(*level))?;
    }
    for (idx, code) in classrooms.iter().enumerate() {
        let row = u32::try_from(idx).map_err(|_| XlsxError::RowColumnLimitError)?;
        sheet.write_string(row, 2, code)?;
    }
    Ok(())
}

fn format_export_gender(gender: Option<&str>) -> &'static str {
    match gender {
        Some("MALE" | "L") => "L",
        Some("FEMALE" | "P") => "P",
        _ => "",
    }
}
