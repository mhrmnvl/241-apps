use std::collections::HashMap;
use std::io::{Cursor, Read};

use platform_core::error::AppError;
use zip::ZipArchive;

use super::domain::{DECOMPRESSED_TOO_LARGE_MESSAGE, INVALID_TEMPLATE_MESSAGE};
use super::xml_text::{find_tag_start, read_attr, read_prefixed_attr, unescape_xml};
use super::xml_values::parse_shared_strings;

pub(super) struct DecompressionBudget {
    remaining: usize,
}

impl DecompressionBudget {
    pub(super) const fn new(max_bytes: usize) -> Self {
        Self {
            remaining: max_bytes,
        }
    }

    pub(super) fn read_entry_text<R: Read>(&mut self, reader: &mut R) -> Result<String, AppError> {
        let mut out = Vec::new();
        let mut chunk = [0_u8; 8192];
        loop {
            let read_len = reader
                .read(&mut chunk)
                .map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))?;
            if read_len == 0 {
                break;
            }
            if read_len > self.remaining {
                return Err(AppError::bad_request(DECOMPRESSED_TOO_LARGE_MESSAGE));
            }
            self.remaining -= read_len;
            out.extend_from_slice(&chunk[..read_len]);
        }
        String::from_utf8(out).map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))
    }
}

#[derive(Debug, Clone)]
pub(super) struct SheetPart {
    pub name: String,
    pub part_path: String,
}

fn normalize_target_path(target: &str) -> String {
    if let Some(stripped) = target.strip_prefix('/') {
        stripped.to_owned()
    } else if target.starts_with("xl/") {
        target.to_owned()
    } else {
        format!("xl/{target}")
    }
}

pub(super) fn open_workbook_zip(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>, AppError> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))
}

pub(super) fn read_zip_text(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut DecompressionBudget,
) -> Result<String, AppError> {
    let mut entry = archive
        .by_name(name)
        .map_err(|_| AppError::bad_request(INVALID_TEMPLATE_MESSAGE))?;
    budget.read_entry_text(&mut entry)
}

fn scan_tag_attrs<'a>(xml: &'a str, tag_name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let open_len = 1 + tag_name.len();
    let mut cursor = 0;
    while let Some(start) = find_tag_start(xml, tag_name, cursor) {
        let Some(gt_rel) = xml[start..].find('>') else {
            break;
        };
        let gt = start + gt_rel;
        let end = if gt > start && xml.as_bytes()[gt - 1] == b'/' {
            gt - 1
        } else {
            gt
        };
        out.push(&xml[start + open_len..end]);
        cursor = gt + 1;
    }
    out
}

pub(super) fn resolve_workbook_sheets(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut DecompressionBudget,
) -> Result<Vec<SheetPart>, AppError> {
    let workbook_xml = read_zip_text(archive, "xl/workbook.xml", budget)?;
    let rels_xml = read_zip_text(archive, "xl/_rels/workbook.xml.rels", budget)?;

    let mut target_by_rel: HashMap<String, String> = HashMap::new();
    for attrs in scan_tag_attrs(&rels_xml, "Relationship") {
        if let (Some(id), Some(target)) = (read_attr(attrs, "Id"), read_attr(attrs, "Target")) {
            target_by_rel.insert(id.to_owned(), normalize_target_path(target));
        }
    }

    let mut sheets = Vec::new();
    for attrs in scan_tag_attrs(&workbook_xml, "sheet") {
        let (Some(raw_name), Some(rel_id)) =
            (read_attr(attrs, "name"), read_prefixed_attr(attrs, ":id"))
        else {
            continue;
        };
        let Some(part_path) = target_by_rel.get(rel_id) else {
            return Err(AppError::bad_request(INVALID_TEMPLATE_MESSAGE));
        };
        if archive.index_for_name(part_path).is_none() {
            return Err(AppError::bad_request(INVALID_TEMPLATE_MESSAGE));
        }
        sheets.push(SheetPart {
            name: unescape_xml(raw_name),
            part_path: part_path.clone(),
        });
    }
    if sheets.is_empty() {
        return Err(AppError::bad_request(INVALID_TEMPLATE_MESSAGE));
    }
    Ok(sheets)
}

pub(super) fn load_shared_strings(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut DecompressionBudget,
) -> Result<Vec<String>, AppError> {
    if archive.index_for_name("xl/sharedStrings.xml").is_none() {
        return Ok(Vec::new());
    }
    let xml = read_zip_text(archive, "xl/sharedStrings.xml", budget)?;
    Ok(parse_shared_strings(&xml))
}
