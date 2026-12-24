use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::sync::OnceLock;

use platform_core::error::AppError;
use regex::Regex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub(crate) const MAX_ENTRIES: usize = 1_000;
pub(crate) const MAX_EXPANDED_BYTES: u64 = 60 * 1024 * 1024;
pub(crate) const MAX_XML_BYTES: u64 = 20 * 1024 * 1024;

pub(crate) const TOO_BIG: &str = "EXPANDED_FILE_TOO_LARGE";
pub(crate) const TOO_MANY_ENTRIES: &str = "TOO_MANY_FILE_PARTS";
pub(crate) const INVALID_ARCHIVE: &str = "FILE_CONTENT_MISMATCH";

const READ_CHUNK_BYTES: usize = 16 * 1024;
static WORKSHEET_RE: OnceLock<Option<Regex>> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
pub(crate) struct XmlBudget {
    pub is_xml: fn(&str) -> bool,
    pub part_limit: fn(&str) -> u64,
    pub total: u64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ArchiveLimits {
    pub part_bytes: u64,
    pub total_bytes: u64,
    pub max_sheets: usize,
    pub code: &'static str,
}

pub(crate) fn is_xml_entry(name: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("xml") || ext.eq_ignore_ascii_case("rels"))
}

fn default_part_limit(_name: &str) -> u64 {
    MAX_XML_BYTES
}

pub(crate) const DEFAULT_XML_BUDGET: XmlBudget = XmlBudget {
    is_xml: is_xml_entry,
    part_limit: default_part_limit,
    total: MAX_EXPANDED_BYTES,
};

fn is_worksheet_like(name: &str) -> bool {
    WORKSHEET_RE
        .get_or_init(|| Regex::new(r"(?i)xl/worksheets/sheet\d+\.xml").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

fn open_checked<'a>(
    bytes: &'a [u8],
    limits: Option<&ArchiveLimits>,
) -> Result<ZipArchive<Cursor<&'a [u8]>>, AppError> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|_| AppError::bad_request(INVALID_ARCHIVE))?;
    if archive.len() > MAX_ENTRIES {
        return Err(AppError::bad_request(TOO_MANY_ENTRIES));
    }
    let total_limit = limits.map_or(MAX_EXPANDED_BYTES, |lim| lim.total_bytes);
    let too_big_code = limits.map_or(TOO_BIG, |lim| lim.code);
    let mut declared: u64 = 0;
    let mut sheets: usize = 0;
    for idx in 0..archive.len() {
        let raw = archive
            .by_index_raw(idx)
            .map_err(|_| AppError::bad_request(INVALID_ARCHIVE))?;
        declared = declared.saturating_add(raw.size());
        if declared > total_limit {
            return Err(AppError::bad_request(too_big_code));
        }
        let name = raw
            .name()
            .map_err(|_| AppError::bad_request(INVALID_ARCHIVE))?;
        if limits.is_some() && is_worksheet_like(&name) {
            sheets += 1;
        }
    }
    if let Some(lim) = limits
        && sheets > lim.max_sheets
    {
        return Err(AppError::bad_request(lim.code));
    }
    Ok(archive)
}

fn read_within(
    reader: &mut dyn Read,
    limit: u64,
    keep: bool,
    too_big_code: &str,
) -> Result<(u64, Option<Vec<u8>>), AppError> {
    let mut buf = [0_u8; READ_CHUNK_BYTES];
    let mut seen: u64 = 0;
    let mut collected = keep.then(Vec::new);
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(err)
                if err
                    .to_string()
                    .contains("larger than its declared uncompressed size") =>
            {
                return Err(AppError::bad_request(too_big_code));
            }
            Err(_) => return Err(AppError::bad_request(INVALID_ARCHIVE)),
        };
        if n == 0 {
            break;
        }
        seen = seen.saturating_add(u64::try_from(n).unwrap_or(u64::MAX));
        if seen > limit {
            return Err(AppError::bad_request(too_big_code));
        }
        if let Some(ref mut out) = collected {
            out.extend_from_slice(&buf[..n]);
        }
    }
    Ok((seen, collected))
}

pub(crate) fn inflate_archive<F>(
    bytes: &[u8],
    xml: &XmlBudget,
    keep: F,
    limits: Option<&ArchiveLimits>,
) -> Result<BTreeMap<String, Vec<u8>>, AppError>
where
    F: Fn(&str) -> bool,
{
    let mut archive = open_checked(bytes, limits)?;
    let total = limits.map_or(MAX_EXPANDED_BYTES, |lim| lim.total_bytes);
    let too_big_code = limits.map_or(TOO_BIG, |lim| lim.code);
    let mut files = BTreeMap::new();
    let mut expanded: u64 = 0;
    let mut xml_expanded: u64 = 0;
    for idx in 0..archive.len() {
        let mut entry = archive
            .by_index(idx)
            .map_err(|_| AppError::bad_request(INVALID_ARCHIVE))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|_| AppError::bad_request(INVALID_ARCHIVE))?
            .into_owned();
        let counted = (xml.is_xml)(&name);
        let remaining = total.saturating_sub(expanded);
        let budget = if counted {
            remaining
                .min((xml.part_limit)(&name))
                .min(xml.total.saturating_sub(xml_expanded))
        } else {
            remaining
        };
        let limit = limits.map_or(budget, |lim| budget.min(lim.part_bytes));
        let (seen, data) = read_within(&mut entry, limit, keep(&name), too_big_code)?;
        expanded = expanded.saturating_add(seen);
        if counted {
            xml_expanded = xml_expanded.saturating_add(seen);
        }
        if let Some(bytes) = data {
            files.insert(name, bytes);
        }
    }
    Ok(files)
}

pub(crate) fn rebuild_archive(files: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, AppError> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, content) in files {
            writer
                .start_file(name, opts)
                .map_err(|err| AppError::internal(format!("rebuild zip entry: {err}")))?;
            writer
                .write_all(content)
                .map_err(|err| AppError::internal(format!("rebuild zip write: {err}")))?;
        }
        writer
            .finish()
            .map_err(|err| AppError::internal(format!("rebuild zip finish: {err}")))?;
    }
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read, Write};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn zip_of(entries: &[(&str, &[u8])]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, data) in entries {
                writer.start_file(*name, opts)?;
                writer.write_all(data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    }

    fn forge_uncompressed_sizes(raw: &[u8]) -> Vec<u8> {
        let mut out = raw.to_vec();
        for (sig, offset) in [(0x0403_4b50_u32, 22_usize), (0x0201_4b50_u32, 24_usize)] {
            let sig_bytes = sig.to_le_bytes();
            let mut at = 0;
            while at + offset + 4 <= out.len() {
                if out[at..at + 4] == sig_bytes {
                    out[at + offset..at + offset + 4].copy_from_slice(&100_u32.to_le_bytes());
                }
                at += 1;
            }
        }
        out
    }

    fn assert_safe_archive(bytes: &[u8]) -> Result<(), AppError> {
        let _ = inflate_archive(bytes, &DEFAULT_XML_BUDGET, |_| false, None)?;
        Ok(())
    }

    fn normalize_archive(
        bytes: &[u8],
        limits: Option<&ArchiveLimits>,
    ) -> Result<Vec<u8>, AppError> {
        let files = inflate_archive(bytes, &DEFAULT_XML_BUDGET, |_| true, limits)?;
        rebuild_archive(&files)
    }

    #[test]
    fn accepts_ordinary_archive_and_normalizes_utf8() -> TestResult {
        let raw = zip_of(&[
            ("[Content_Types].xml", b"<Types/>"),
            (
                "xl/worksheets/sheet1.xml",
                "<worksheet>مَا</worksheet>".as_bytes(),
            ),
        ])?;
        assert_safe_archive(&raw)?;

        let normalized = normalize_archive(&raw, None)?;
        let mut archive = ZipArchive::new(Cursor::new(normalized))?;
        assert_eq!(archive.len(), 2);
        let mut sheet = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")?
            .read_to_string(&mut sheet)?;
        assert_eq!(sheet, "<worksheet>مَا</worksheet>");
        Ok(())
    }

    #[test]
    fn rejects_zip_bomb_and_forged_headers() -> TestResult {
        let big = vec![0_u8; 64 * 1024 * 1024];
        let bomb = zip_of(&[("big.xml", &big)])?;
        assert!(bomb.len() < 1024 * 1024);
        assert_eq!(
            assert_safe_archive(&bomb)
                .err()
                .map(|e| e.into_refusal().code),
            Some(TOO_BIG.to_owned())
        );

        let forged = forge_uncompressed_sizes(&bomb);
        assert_eq!(
            assert_safe_archive(&forged)
                .err()
                .map(|e| e.into_refusal().code),
            Some(TOO_BIG.to_owned())
        );
        assert_eq!(
            normalize_archive(&forged, None)
                .err()
                .map(|e| e.into_refusal().code),
            Some(TOO_BIG.to_owned())
        );
        Ok(())
    }

    #[test]
    fn rejects_xml_over_20_mib_but_allows_large_media() -> TestResult {
        let payload = vec![b' '; 24 * 1024 * 1024];
        let xml_archive = zip_of(&[("word/document.xml", &payload)])?;
        assert_eq!(
            assert_safe_archive(&xml_archive)
                .err()
                .map(|e| e.into_refusal().code),
            Some(TOO_BIG.to_owned())
        );

        let pic_archive = zip_of(&[
            ("word/document.xml", b"<w:document/>"),
            ("word/media/image1.png", &payload),
        ])?;
        assert_safe_archive(&pic_archive)?;
        Ok(())
    }

    #[test]
    fn rejects_too_many_entries_invalid_zip_and_custom_sheet_limits() -> TestResult {
        let names: Vec<String> = (0..1001).map(|i| format!("f{i}.xml")).collect();
        let pairs: Vec<(&str, &[u8])> = names
            .iter()
            .map(|n| (n.as_str(), b"x".as_slice()))
            .collect();
        let crowded = zip_of(&pairs)?;
        assert_eq!(
            assert_safe_archive(&crowded)
                .err()
                .map(|e| e.into_refusal().code),
            Some(TOO_MANY_ENTRIES.to_owned())
        );

        assert_eq!(
            assert_safe_archive(b"PK\x03\x04junk")
                .err()
                .map(|e| e.into_refusal().code),
            Some(INVALID_ARCHIVE.to_owned())
        );

        let multi = zip_of(&[
            ("xl/worksheets/sheet1.xml", b"<a/>"),
            ("xl/worksheets/sheet2.xml", b"<a/>"),
            ("xl/worksheets/sheet3.xml", b"<a/>"),
        ])?;
        let limits = ArchiveLimits {
            part_bytes: 1024,
            total_bytes: 4096,
            max_sheets: 2,
            code: "TOO_MANY_WORKSHEETS",
        };
        assert_eq!(
            normalize_archive(&multi, Some(&limits))
                .err()
                .map(|e| e.into_refusal().code),
            Some("TOO_MANY_WORKSHEETS".to_owned())
        );
        Ok(())
    }
}
