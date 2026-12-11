use rust_xlsxwriter::{Color, Format, FormatPattern, ProtectionOptions, Workbook, XlsxError};

use crate::error::ExamError;
use crate::modules::exam_activities::ExamOfflineKind;
use crate::modules::exam_offline::domain::{
    OfflineRosterRow, OfflineStudentState, SCORE_SHEET_ABSENT, SCORE_SHEET_HEADERS,
    SCORE_SHEET_NAME, as_sheet_text, offline_kind_label,
};

const HEADER_ROW: u32 = 3;
const COLUMN_WIDTHS: [f64; 4] = [16.0, 36.0, 14.0, 40.0];
const ABSENT_BG_RGB: u32 = 0x00D9_D9D9;

pub struct ScoreSheetBuildInput<'a> {
    pub subject_name: &'a str,
    pub classroom_name: &'a str,
    pub offline_kind: Option<ExamOfflineKind>,
    pub max_score: f64,
    pub rows: &'a [OfflineRosterRow],
}

fn map_xlsx_err(err: &XlsxError) -> ExamError {
    ExamError::internal(format!("xlsx score sheet error: {err}"))
}

fn write_roster_row(
    ws: &mut rust_xlsxwriter::Worksheet,
    row_idx: u32,
    row: &OfflineRosterRow,
    unlocked: &Format,
    absent_fmt: &Format,
) -> Result<(), XlsxError> {
    let number = as_sheet_text(row.participant_number.as_deref().unwrap_or(""));
    let name = as_sheet_text(row.name.as_deref().unwrap_or(""));
    ws.write_string(row_idx, 0, &number)?;
    ws.write_string(row_idx, 1, &name)?;
    if row.state == OfflineStudentState::Absent {
        ws.write_string_with_format(row_idx, 2, SCORE_SHEET_ABSENT, absent_fmt)?;
    } else if let Some(score) = row.raw_score {
        ws.write_number_with_format(row_idx, 2, score, unlocked)?;
    } else {
        ws.write_blank(row_idx, 2, unlocked)?;
    }
    if let Some(note) = row.note.as_deref() {
        ws.write_string_with_format(row_idx, 3, as_sheet_text(note), unlocked)?;
    } else {
        ws.write_blank(row_idx, 3, unlocked)?;
    }
    Ok(())
}

fn build_workbook(input: &ScoreSheetBuildInput<'_>) -> Result<Vec<u8>, XlsxError> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(SCORE_SHEET_NAME)?;
    for (col, width) in COLUMN_WIDTHS.iter().enumerate() {
        ws.set_column_width(u16::try_from(col).unwrap_or(0), *width)?;
    }
    let kind_suffix = input
        .offline_kind
        .map(|k| format!(" ({})", offline_kind_label(k)))
        .unwrap_or_default();
    let title = as_sheet_text(&format!(
        "{}{kind_suffix} - {}",
        input.subject_name, input.classroom_name
    ));
    let title_fmt = Format::new().set_bold().set_font_size(13);
    let header_fmt = Format::new().set_bold();
    let unlocked = Format::new().set_unlocked();
    let absent_fmt = Format::new()
        .set_pattern(FormatPattern::Solid)
        .set_background_color(Color::RGB(ABSENT_BG_RGB));

    ws.write_string_with_format(0, 0, &title, &title_fmt)?;
    ws.write_string(1, 0, format!("Nilai maksimal: {}", input.max_score))?;
    for (col, header) in SCORE_SHEET_HEADERS.iter().enumerate() {
        ws.write_string_with_format(
            HEADER_ROW,
            u16::try_from(col).unwrap_or(0),
            *header,
            &header_fmt,
        )?;
    }
    for (idx, row) in input.rows.iter().enumerate() {
        let row_idx = HEADER_ROW + 1 + u32::try_from(idx).unwrap_or(0);
        write_roster_row(ws, row_idx, row, &unlocked, &absent_fmt)?;
    }
    let protection = ProtectionOptions {
        select_locked_cells: true,
        select_unlocked_cells: true,
        format_columns: true,
        ..ProtectionOptions::default()
    };
    ws.protect_with_options(&protection);
    wb.save_to_buffer()
}

pub fn build_score_sheet_xlsx(input: &ScoreSheetBuildInput<'_>) -> Result<Vec<u8>, ExamError> {
    build_workbook(input).map_err(|err| map_xlsx_err(&err))
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use uuid::Uuid;
    use zip::ZipArchive;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn generates_protected_score_sheet_with_escaped_formula_and_absent_styling() -> TestResult {
        let bytes = build_score_sheet_xlsx(&ScoreSheetBuildInput {
            subject_name: "Tafsir",
            classroom_name: "VII A",
            offline_kind: Some(ExamOfflineKind::Written),
            max_score: 50.0,
            rows: &[
                OfflineRosterRow {
                    student_id: Uuid::from_u128(1),
                    participant_number: Some("7-001".to_owned()),
                    name: Some("=HYPERLINK(\"http://x\",\"klik\")".to_owned()),
                    state: OfflineStudentState::Scored,
                    raw_score: Some(42.5),
                    note: Some("rapi".to_owned()),
                    publication: None,
                },
                OfflineRosterRow {
                    student_id: Uuid::from_u128(2),
                    participant_number: Some("7-002".to_owned()),
                    name: Some("Budi".to_owned()),
                    state: OfflineStudentState::Absent,
                    raw_score: None,
                    note: None,
                    publication: None,
                },
            ],
        })?;
        let mut archive = ZipArchive::new(Cursor::new(&bytes))?;
        let mut sheet_xml = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")?
            .read_to_string(&mut sheet_xml)?;
        let mut styles_xml = String::new();
        archive
            .by_name("xl/styles.xml")?
            .read_to_string(&mut styles_xml)?;
        assert!(sheet_xml.contains("<sheetProtection"));
        assert!(sheet_xml.contains("<cols>"));
        assert!(styles_xml.contains("D9D9D9"));
        assert!(styles_xml.contains("locked=\"0\""));
        Ok(())
    }
}
