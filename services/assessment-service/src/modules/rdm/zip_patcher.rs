use std::collections::HashMap;
use std::io::{Cursor, Write};

use platform_core::error::AppError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::domain::{INVALID_TEMPLATE_MESSAGE, StudentMatchRow};
use super::xml_patch::{RdmSheetPatch, patch_sheet_xml};
use super::xml_sheet::{find_rows, parse_cells};
use super::xml_values::{read_cell_student_id, read_cell_text};
use super::zip_archive::{
    DecompressionBudget, load_shared_strings, open_workbook_zip, read_zip_text,
    resolve_workbook_sheets,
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
    let mut archive = open_workbook_zip(bytes)?;
    let sheets = resolve_workbook_sheets(&mut archive, &mut budget)?;
    let first = sheets
        .first()
        .ok_or_else(|| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))?;
    let shared_strings = load_shared_strings(&mut archive, &mut budget)?;
    let first_xml = read_zip_text(&mut archive, &first.part_path, &mut budget)?;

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
        let nis = cells
            .iter()
            .find(|c| c.col_num == 3)
            .map(|c| read_cell_student_id(c.span.attrs, c.span.inner_xml, &shared_strings))
            .unwrap_or_default();
        let nisn = cells
            .iter()
            .find(|c| c.col_num == 4)
            .map(|c| read_cell_student_id(c.span.attrs, c.span.inner_xml, &shared_strings))
            .unwrap_or_default();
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
    let mut archive = open_workbook_zip(bytes)?;
    let sheets = resolve_workbook_sheets(&mut archive, &mut budget)?;
    let part_by_name: HashMap<&str, &str> = sheets
        .iter()
        .map(|s| (s.name.as_str(), s.part_path.as_str()))
        .collect();

    let mut patched_xml: HashMap<String, String> = HashMap::new();
    for patch in patches {
        let Some(&part_path) = part_by_name.get(patch.sheet_name.as_str()) else {
            return Err(AppError::bad_request(format!(
                "Sheet \"{}\" tidak ditemukan di template RDM",
                patch.sheet_name
            )));
        };
        let sheet_xml = read_zip_text(&mut archive, part_path, &mut budget)?;
        let updated = patch_sheet_xml(&sheet_xml, patch)?;
        patched_xml.insert(part_path.to_owned(), updated);
    }

    rewrite_zip_archive(&mut archive, &patched_xml)
}

fn rewrite_zip_archive(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    patched_xml: &HashMap<String, String>,
) -> Result<Vec<u8>, AppError> {
    let mut out = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut out);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for idx in 0..archive.len() {
            let raw_entry = archive
                .by_index_raw(idx)
                .map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))?;
            let entry_name = raw_entry
                .name()
                .map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))?
                .into_owned();
            if let Some(xml) = patched_xml.get(&entry_name) {
                drop(raw_entry);
                writer
                    .start_file(&entry_name, opts)
                    .map_err(|e| AppError::internal(format!("zip write error: {e}")))?;
                writer
                    .write_all(xml.as_bytes())
                    .map_err(|e| AppError::internal(format!("zip write error: {e}")))?;
            } else {
                writer
                    .raw_copy_file(raw_entry)
                    .map_err(|e| AppError::internal(format!("zip copy error: {e}")))?;
            }
        }
        writer
            .finish()
            .map_err(|e| AppError::internal(format!("zip finish error: {e}")))?;
    }
    Ok(out.into_inner())
}
