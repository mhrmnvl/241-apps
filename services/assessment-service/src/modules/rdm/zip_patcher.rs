use std::collections::HashMap;

use platform_core::error::AppError;

use super::domain::{StudentMatchRow, workbook_error};
use super::xml_patch::{RdmSheetPatch, patch_sheet_xml};
use crate::shared::xlsx::xml_sheet::{find_rows, parse_cells};
use crate::shared::xlsx::xml_values::{read_cell_student_id, read_cell_text};
use crate::shared::xlsx::zip_archive::{
    DecompressionBudget, load_shared_strings, open_workbook_zip, read_zip_text,
    resolve_workbook_sheets, rewrite_zip_archive,
};

#[derive(Debug, Clone)]
pub(super) struct RdmTemplateReadResult {
    pub sheet_names: Vec<String>,
    pub e2: Option<String>,
    pub rows: Vec<StudentMatchRow>,
}

pub(super) fn read_rdm_template_rows(
    bytes: &[u8],
    max_uncompressed: usize,
) -> Result<RdmTemplateReadResult, AppError> {
    let mut budget = DecompressionBudget::new(max_uncompressed);
    let mut archive = open_workbook_zip(bytes).map_err(workbook_error)?;
    let sheets = resolve_workbook_sheets(&mut archive, &mut budget).map_err(workbook_error)?;
    let first = sheets
        .first()
        .ok_or_else(|| AppError::bad_request("NOT_RDM_TEMPLATE"))?;
    let shared_strings = load_shared_strings(&mut archive, &mut budget).map_err(workbook_error)?;
    let first_xml =
        read_zip_text(&mut archive, &first.part_path, &mut budget).map_err(workbook_error)?;

    let mut e2 = None;
    let mut rows = Vec::new();
    for parsed_row in find_rows(&first_xml) {
        if parsed_row.row_number == 2 {
            if let Some(cell) = parse_cells(parsed_row.span.inner_xml)
                .into_iter()
                .find(|c| c.cell_ref == "E2")
            {
                e2 = read_cell_text(cell.span.attrs, cell.span.inner_xml, &shared_strings);
            }
            continue;
        }
        if parsed_row.row_number < 7 {
            continue;
        }
        let cells = parse_cells(parsed_row.span.inner_xml);
        let nis = cells.iter().find(|c| c.col_num == 3).map_or_default(|c| {
            read_cell_student_id(c.span.attrs, c.span.inner_xml, &shared_strings)
        });
        let nisn = cells.iter().find(|c| c.col_num == 4).map_or_default(|c| {
            read_cell_student_id(c.span.attrs, c.span.inner_xml, &shared_strings)
        });
        if !nis.is_empty() || !nisn.is_empty() {
            rows.push(StudentMatchRow {
                row: parsed_row.row_number,
                nis,
                nisn,
            });
        }
    }
    rows.sort_by_key(|r| r.row);
    Ok(RdmTemplateReadResult {
        sheet_names: sheets.into_iter().map(|s| s.name).collect(),
        e2,
        rows,
    })
}

pub(super) fn patch_rdm_template(
    bytes: &[u8],
    patches: &[RdmSheetPatch],
    max_uncompressed: usize,
) -> Result<Vec<u8>, AppError> {
    let mut budget = DecompressionBudget::new(max_uncompressed);
    let mut archive = open_workbook_zip(bytes).map_err(workbook_error)?;
    let sheets = resolve_workbook_sheets(&mut archive, &mut budget).map_err(workbook_error)?;
    let part_by_name: HashMap<&str, &str> = sheets
        .iter()
        .map(|s| (s.name.as_str(), s.part_path.as_str()))
        .collect();

    let mut patched_xml: HashMap<String, String> = HashMap::new();
    for patch in patches {
        let Some(&part_path) = part_by_name.get(patch.sheet_name.as_str()) else {
            return Err(AppError::bad_request("RDM_TEMPLATE_SHEET_MISSING")
                .with("sheet", &patch.sheet_name));
        };
        let sheet_xml =
            read_zip_text(&mut archive, part_path, &mut budget).map_err(workbook_error)?;
        let updated = patch_sheet_xml(&sheet_xml, patch)?;
        patched_xml.insert(part_path.to_owned(), updated);
    }

    rewrite_zip_archive(&mut archive, &patched_xml).map_err(workbook_error)
}
