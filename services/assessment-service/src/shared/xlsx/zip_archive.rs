use std::collections::HashMap;
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::xml_text::{find_tag_start, read_attr, read_prefixed_attr, unescape_xml};
use super::xml_values::parse_shared_strings;

#[derive(Debug)]
pub(crate) enum XlsxError {
    Invalid,
    TooLarge,
    Write(String),
}

pub(crate) struct DecompressionBudget {
    remaining: usize,
}

impl DecompressionBudget {
    pub(crate) const fn new(max_bytes: usize) -> Self {
        Self {
            remaining: max_bytes,
        }
    }

    fn read_entry_bytes<R: Read>(&mut self, reader: &mut R) -> Result<Vec<u8>, XlsxError> {
        let mut out = Vec::new();
        let mut chunk = [0_u8; 8192];
        loop {
            let read_len = reader.read(&mut chunk).map_err(|_| XlsxError::Invalid)?;
            if read_len == 0 {
                break;
            }
            if read_len > self.remaining {
                return Err(XlsxError::TooLarge);
            }
            self.remaining -= read_len;
            out.extend_from_slice(&chunk[..read_len]);
        }
        Ok(out)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SheetPart {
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

pub(crate) fn open_workbook_zip(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>, XlsxError> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|_| XlsxError::Invalid)
}

pub(crate) fn read_zip_text(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut DecompressionBudget,
) -> Result<String, XlsxError> {
    let bytes = read_zip_bytes(archive, name, budget)?;
    String::from_utf8(bytes).map_err(|_| XlsxError::Invalid)
}

pub(crate) fn read_zip_bytes(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut DecompressionBudget,
) -> Result<Vec<u8>, XlsxError> {
    let mut entry = archive.by_name(name).map_err(|_| XlsxError::Invalid)?;
    budget.read_entry_bytes(&mut entry)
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

pub(crate) fn resolve_workbook_sheets(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut DecompressionBudget,
) -> Result<Vec<SheetPart>, XlsxError> {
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
            return Err(XlsxError::Invalid);
        };
        if archive.index_for_name(part_path).is_none() {
            return Err(XlsxError::Invalid);
        }
        sheets.push(SheetPart {
            name: unescape_xml(raw_name),
            part_path: part_path.clone(),
        });
    }
    if sheets.is_empty() {
        return Err(XlsxError::Invalid);
    }
    Ok(sheets)
}

pub(crate) fn load_shared_strings(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    budget: &mut DecompressionBudget,
) -> Result<Vec<String>, XlsxError> {
    if archive.index_for_name("xl/sharedStrings.xml").is_none() {
        return Ok(Vec::new());
    }
    let xml = read_zip_text(archive, "xl/sharedStrings.xml", budget)?;
    Ok(parse_shared_strings(&xml))
}

pub(crate) fn rewrite_zip_archive(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    patched_xml: &HashMap<String, String>,
) -> Result<Vec<u8>, XlsxError> {
    let mut out = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut out);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for idx in 0..archive.len() {
            let raw_entry = archive.by_index_raw(idx).map_err(|_| XlsxError::Invalid)?;
            let entry_name = raw_entry
                .name()
                .map_err(|_| XlsxError::Invalid)?
                .into_owned();
            if let Some(xml) = patched_xml.get(&entry_name) {
                drop(raw_entry);
                writer
                    .start_file(&entry_name, opts)
                    .map_err(|e| XlsxError::Write(format!("zip write error: {e}")))?;
                writer
                    .write_all(xml.as_bytes())
                    .map_err(|e| XlsxError::Write(format!("zip write error: {e}")))?;
            } else {
                writer
                    .raw_copy_file(raw_entry)
                    .map_err(|e| XlsxError::Write(format!("zip copy error: {e}")))?;
            }
        }
        writer
            .finish()
            .map_err(|e| XlsxError::Write(format!("zip finish error: {e}")))?;
    }
    Ok(out.into_inner())
}
