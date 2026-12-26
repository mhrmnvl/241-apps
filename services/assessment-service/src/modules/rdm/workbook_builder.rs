use std::collections::BTreeMap;
use std::fmt::Display;

use rust_xlsxwriter::{
    DataValidation, DataValidationRule, Format, FormatAlign, ProtectionOptions, Workbook, Worksheet,
};
use service_kit::error::AppError;

use super::domain::{RDM_MAX_SUMMATIVE_SHEETS, RdmKind};

const FIRST_STUDENT_ROW: u32 = 6;
const COLUMN_WIDTHS: [(u16, f64, bool); 7] = [
    (0, 6.0, false),
    (1, 24.0, true),
    (2, 14.0, false),
    (3, 16.0, false),
    (4, 30.0, false),
    (5, 12.0, false),
    (6, 12.0, true),
];
const TABLE_HEADERS: [&str; 6] = ["No", "ID Siswa", "NIS", "Nisn", "Nama", "Nilai"];

#[derive(Debug, Clone)]
pub(super) struct RdmWorkbookStudent {
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone)]
pub(super) struct RdmWorkbookSheetInput {
    pub name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: BTreeMap<usize, i32>,
}

#[derive(Debug, Clone)]
pub(super) struct BuildRdmWorkbookInput {
    pub kind: RdmKind,
    pub class_subject: String,
    pub students: Vec<RdmWorkbookStudent>,
    pub sheets: Vec<RdmWorkbookSheetInput>,
    pub summative_sheets: Option<usize>,
}

struct SheetFormats {
    base: Format,
    name: Format,
    material: Format,
    kktp: Format,
    score: Format,
}

impl SheetFormats {
    fn new() -> Self {
        Self {
            base: Format::new(),
            name: Format::new()
                .set_unlocked()
                .set_align(FormatAlign::VerticalCenter),
            material: Format::new()
                .set_unlocked()
                .set_align(FormatAlign::VerticalCenter)
                .set_text_wrap(),
            kktp: Format::new().set_unlocked().set_num_format("0"),
            score: Format::new().set_unlocked().set_num_format("0"),
        }
    }
}

fn xlsx_err(err: impl Display) -> AppError {
    AppError::internal(format!("xlsx write error: {err}"))
}

fn configure_columns(sheet: &mut Worksheet) -> Result<(), AppError> {
    for (col, width, hidden) in COLUMN_WIDTHS {
        sheet.set_column_width(col, width).map_err(xlsx_err)?;
        if hidden {
            sheet.set_column_hidden(col).map_err(xlsx_err)?;
        }
    }
    Ok(())
}

fn write_sheet_header(
    sheet: &mut Worksheet,
    kind: RdmKind,
    class_subject: &str,
    sheet_input: Option<&RdmWorkbookSheetInput>,
    formats: &SheetFormats,
) -> Result<(), AppError> {
    let title = match kind {
        RdmKind::Sas => "Nilai SAS",
        RdmKind::Summative => "Nilai Sumatif",
    };
    sheet
        .merge_range(0, 0, 0, 5, title, &formats.base)
        .map_err(xlsx_err)?;
    sheet.write_string(1, 0, "Nama").map_err(xlsx_err)?;
    let item_name = sheet_input.map_or("", |s| s.name.as_str());
    sheet
        .merge_range(1, 1, 1, 2, item_name, &formats.name)
        .map_err(xlsx_err)?;
    sheet
        .write_string(1, 3, "Kelas / Mapel")
        .map_err(xlsx_err)?;
    sheet
        .merge_range(1, 4, 1, 5, class_subject, &formats.base)
        .map_err(xlsx_err)?;
    sheet
        .merge_range(2, 0, 3, 0, "Materi", &formats.base)
        .map_err(xlsx_err)?;
    let material = sheet_input
        .and_then(|s| s.material.as_deref())
        .unwrap_or("");
    sheet
        .merge_range(2, 1, 3, 5, material, &formats.material)
        .map_err(xlsx_err)?;
    sheet.write_string(4, 0, "KKTP").map_err(xlsx_err)?;
    if let Some(kktp) = sheet_input.and_then(|s| s.kktp) {
        sheet
            .write_number_with_format(4, 2, f64::from(kktp), &formats.kktp)
            .map_err(xlsx_err)?;
    } else {
        sheet.write_blank(4, 2, &formats.kktp).map_err(xlsx_err)?;
    }
    for (idx, label) in TABLE_HEADERS.iter().enumerate() {
        let col = u16::try_from(idx).map_err(xlsx_err)?;
        sheet.write_string(5, col, *label).map_err(xlsx_err)?;
    }
    Ok(())
}

fn write_student_rows(
    sheet: &mut Worksheet,
    students: &[RdmWorkbookStudent],
    sheet_input: Option<&RdmWorkbookSheetInput>,
    score_fmt: &Format,
) -> Result<(), AppError> {
    for (idx, student) in students.iter().enumerate() {
        let row = FIRST_STUDENT_ROW + u32::try_from(idx).map_err(xlsx_err)?;
        let seq = u32::try_from(idx + 1).map_err(xlsx_err)?;
        sheet
            .write_number(row, 0, f64::from(seq))
            .map_err(xlsx_err)?;
        if let Some(nis) = student.nis.as_deref().filter(|v| !v.is_empty()) {
            sheet.write_string(row, 2, nis).map_err(xlsx_err)?;
        }
        if let Some(nisn) = student.nisn.as_deref().filter(|v| !v.is_empty()) {
            sheet.write_string(row, 3, nisn).map_err(xlsx_err)?;
        }
        sheet
            .write_string(row, 4, &student.name)
            .map_err(xlsx_err)?;
        if let Some(&score) = sheet_input.and_then(|s| s.scores.get(&idx)) {
            sheet
                .write_number_with_format(row, 5, f64::from(score), score_fmt)
                .map_err(xlsx_err)?;
        } else {
            sheet.write_blank(row, 5, score_fmt).map_err(xlsx_err)?;
        }
    }
    if !students.is_empty() {
        let last_row = FIRST_STUDENT_ROW + u32::try_from(students.len() - 1).map_err(xlsx_err)?;
        let validation = DataValidation::new()
            .allow_whole_number(DataValidationRule::Between(0, 100))
            .ignore_blank(true);
        sheet
            .add_data_validation(FIRST_STUDENT_ROW, 5, last_row, 5, &validation)
            .map_err(xlsx_err)?;
    }
    Ok(())
}

pub(super) fn build_rdm_workbook(input: &BuildRdmWorkbookInput) -> Result<Vec<u8>, AppError> {
    let mut workbook = Workbook::new();
    let formats = SheetFormats::new();
    let protection = ProtectionOptions {
        select_locked_cells: true,
        select_unlocked_cells: true,
        ..ProtectionOptions::default()
    };
    let sheet_names: Vec<String> = match input.kind {
        RdmKind::Sas => vec!["SAS 1".to_owned()],
        RdmKind::Summative => {
            let count = input
                .summative_sheets
                .unwrap_or(RDM_MAX_SUMMATIVE_SHEETS)
                .clamp(1, RDM_MAX_SUMMATIVE_SHEETS);
            (1..=count).map(|idx| format!("SUM {idx}")).collect()
        }
    };

    for (idx, sheet_name) in sheet_names.iter().enumerate() {
        let sheet_input = input.sheets.get(idx);
        let sheet = workbook.add_worksheet();
        sheet.set_name(sheet_name).map_err(xlsx_err)?;
        configure_columns(sheet)?;
        write_sheet_header(
            sheet,
            input.kind,
            &input.class_subject,
            sheet_input,
            &formats,
        )?;
        write_student_rows(sheet, &input.students, sheet_input, &formats.score)?;
        sheet.protect_with_options(&protection);
    }

    workbook.save_to_buffer().map_err(xlsx_err)
}
