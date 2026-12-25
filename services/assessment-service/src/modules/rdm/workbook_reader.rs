use platform_core::error::AppError;

use super::domain::{RdmKind, detect_rdm_kind, workbook_error};
use crate::shared::xlsx::xml_sheet::{ParsedCell, find_rows, parse_cells};
use crate::shared::xlsx::xml_values::{
    CellRawValue, read_cell_raw_value, read_cell_student_id, read_cell_text,
};
use crate::shared::xlsx::zip_archive::{
    DecompressionBudget, load_shared_strings, open_workbook_zip, read_zip_text,
    resolve_workbook_sheets,
};

const FIRST_STUDENT_ROW: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RdmParsedCellValue {
    Empty,
    Valid(i32),
    Invalid,
}

#[derive(Debug, Clone)]
pub(super) struct RdmWorkbookRow {
    pub row: u32,
    pub nis: String,
    pub nisn: String,
    pub score: RdmParsedCellValue,
}

#[derive(Debug, Clone)]
pub(super) struct RdmWorkbookSheet {
    pub sheet_name: String,
    pub e2: Option<String>,
    pub name: Option<String>,
    pub material: Option<String>,
    pub kktp: RdmParsedCellValue,
    pub rows: Vec<RdmWorkbookRow>,
}

#[derive(Debug, Clone)]
pub(super) struct RdmWorkbookReadResult {
    pub kind: RdmKind,
    pub e2: Option<String>,
    pub sheets: Vec<RdmWorkbookSheet>,
}

fn parse_rdm_int_cell(cell: Option<&ParsedCell<'_>>, shared: &[String]) -> RdmParsedCellValue {
    let Some(cell) = cell else {
        return RdmParsedCellValue::Empty;
    };
    match read_cell_raw_value(cell.span.attrs, cell.span.inner_xml, shared) {
        CellRawValue::Text(s) => {
            if s.trim().is_empty() {
                RdmParsedCellValue::Empty
            } else {
                RdmParsedCellValue::Invalid
            }
        }
        CellRawValue::Integer(digits) => match digits.parse::<i32>() {
            Ok(val) if (0..=100).contains(&val) => RdmParsedCellValue::Valid(val),
            _ => RdmParsedCellValue::Invalid,
        },
        CellRawValue::Float(num) => {
            if num.is_finite() && num.fract() == 0.0 && (0.0..=100.0).contains(&num) {
                #[expect(clippy::cast_possible_truncation, reason = "checked 0..=100 integer")]
                {
                    RdmParsedCellValue::Valid(num as i32)
                }
            } else {
                RdmParsedCellValue::Invalid
            }
        }
        CellRawValue::Bool(_) => RdmParsedCellValue::Invalid,
    }
}

fn parse_kktp_text(raw: &str) -> RdmParsedCellValue {
    let stripped = raw.trim();
    let after_cmp = stripped
        .strip_prefix(">")
        .or_else(|| stripped.strip_prefix("&gt;"))
        .or_else(|| stripped.strip_prefix('≥'))
        .unwrap_or(stripped);
    let after_eq = after_cmp
        .strip_prefix('=')
        .unwrap_or(after_cmp)
        .trim_start();
    let digit_len = after_eq.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=3).contains(&digit_len) {
        return RdmParsedCellValue::Invalid;
    }
    let rest = after_eq[digit_len..].trim();
    if !rest.is_empty() && (!rest.starts_with('(') || !rest.ends_with(')')) {
        return RdmParsedCellValue::Invalid;
    }
    match after_eq[..digit_len].parse::<i32>() {
        Ok(val) if (0..=100).contains(&val) => RdmParsedCellValue::Valid(val),
        _ => RdmParsedCellValue::Invalid,
    }
}

fn parse_rdm_kktp_cell(cell: Option<&ParsedCell<'_>>, shared: &[String]) -> RdmParsedCellValue {
    let parsed = parse_rdm_int_cell(cell, shared);
    if parsed != RdmParsedCellValue::Invalid {
        return parsed;
    }
    let Some(cell) = cell else {
        return RdmParsedCellValue::Invalid;
    };
    match read_cell_raw_value(cell.span.attrs, cell.span.inner_xml, shared) {
        CellRawValue::Text(raw) => parse_kktp_text(&raw),
        _ => RdmParsedCellValue::Invalid,
    }
}

fn parse_student_row(
    row_num: u32,
    cells: &[ParsedCell<'_>],
    shared: &[String],
) -> Option<RdmWorkbookRow> {
    let nis = cells
        .iter()
        .find(|c| c.col_num == 3)
        .map_or_default(|c| read_cell_student_id(c.span.attrs, c.span.inner_xml, shared));
    let nisn = cells
        .iter()
        .find(|c| c.col_num == 4)
        .map_or_default(|c| read_cell_student_id(c.span.attrs, c.span.inner_xml, shared));
    let score = parse_rdm_int_cell(cells.iter().find(|c| c.col_num == 6), shared);
    if nis.is_empty() && nisn.is_empty() && score == RdmParsedCellValue::Empty {
        None
    } else {
        Some(RdmWorkbookRow {
            row: row_num,
            nis,
            nisn,
            score,
        })
    }
}

fn parse_sheet_xml(sheet_name: String, sheet_xml: &str, shared: &[String]) -> RdmWorkbookSheet {
    let mut e2 = None;
    let mut name = None;
    let mut material = None;
    let mut kktp = RdmParsedCellValue::Empty;
    let mut rows = Vec::new();

    for parsed_row in find_rows(sheet_xml) {
        let cells = parse_cells(parsed_row.span.inner_xml);
        match parsed_row.row_number {
            2 => {
                if let Some(c) = cells.iter().find(|c| c.col_num == 2) {
                    name = read_cell_text(c.span.attrs, c.span.inner_xml, shared);
                }
                if let Some(c) = cells.iter().find(|c| c.col_num == 5) {
                    e2 = read_cell_text(c.span.attrs, c.span.inner_xml, shared);
                }
            }
            3 => {
                if let Some(c) = cells.iter().find(|c| c.col_num == 2) {
                    material = read_cell_text(c.span.attrs, c.span.inner_xml, shared);
                }
            }
            5 => kktp = parse_rdm_kktp_cell(cells.iter().find(|c| c.col_num == 3), shared),
            row_num if row_num >= FIRST_STUDENT_ROW => {
                if let Some(row) = parse_student_row(row_num, &cells, shared) {
                    rows.push(row);
                }
            }
            _ => {}
        }
    }
    rows.sort_by_key(|r| r.row);
    RdmWorkbookSheet {
        sheet_name,
        e2,
        name,
        material,
        kktp,
        rows,
    }
}

pub(super) fn read_rdm_workbook(
    bytes: &[u8],
    max_uncompressed: usize,
) -> Result<RdmWorkbookReadResult, AppError> {
    let mut budget = DecompressionBudget::new(max_uncompressed);
    let mut archive = open_workbook_zip(bytes).map_err(workbook_error)?;
    let sheet_parts = resolve_workbook_sheets(&mut archive, &mut budget).map_err(workbook_error)?;
    let sheet_names: Vec<String> = sheet_parts.iter().map(|s| s.name.clone()).collect();
    let kind = detect_rdm_kind(&sheet_names)?;
    let shared = load_shared_strings(&mut archive, &mut budget).map_err(workbook_error)?;

    let mut sheets = Vec::with_capacity(sheet_parts.len());
    for part in sheet_parts {
        let sheet_xml =
            read_zip_text(&mut archive, &part.part_path, &mut budget).map_err(workbook_error)?;
        sheets.push(parse_sheet_xml(part.name, &sheet_xml, &shared));
    }

    let e2 = sheets.first().and_then(|s| s.e2.clone());
    Ok(RdmWorkbookReadResult { kind, e2, sheets })
}
