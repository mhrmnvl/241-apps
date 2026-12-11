use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::OFFLINE_IMPORT_MAX_BYTES;
use crate::shared::archive_guard::{
    ArchiveLimits, DEFAULT_XML_BUDGET, inflate_archive, rebuild_archive,
};

use super::UNREADABLE_XLSX;
use super::xlsx_rels::validate_package_rels;
use super::xlsx_xml::{OfflineSheetTally, assert_well_formed, strip_layout, tally_sheet_open};

const OFFLINE_LIMITS: ArchiveLimits = ArchiveLimits {
    part_bytes: OFFLINE_IMPORT_MAX_BYTES as u64,
    total_bytes: 4 * OFFLINE_IMPORT_MAX_BYTES as u64,
    max_sheets: 3,
    message: "Berkas terlalu besar untuk diimpor",
};

const MAX_STRING_ELEMENTS: usize = 150_000;
const MAX_STYLE_ELEMENTS: usize = 20_000;

const LAYOUT_TAGS: &[&str] = &[
    "mergeCells",
    "cols",
    "dataValidations",
    "conditionalFormatting",
    "hyperlinks",
    "drawing",
    "legacyDrawing",
    "legacyDrawingHF",
    "picture",
    "tableParts",
    "extLst",
];
const BOOK_LAYOUT: &[&str] = &["definedNames"];

static READ_AS_WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static KEPT_RE: OnceLock<Option<Regex>> = OnceLock::new();

pub(super) fn strip_leading_slash(name: &str) -> &str {
    name.strip_prefix('/').unwrap_or(name)
}

fn is_read_as_worksheet(name: &str) -> bool {
    READ_AS_WS_RE
        .get_or_init(|| Regex::new(r"(?i)xl/worksheets/sheet\d+\.xml").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

pub(super) fn is_worksheet(name: &str) -> bool {
    WS_RE
        .get_or_init(|| Regex::new(r"^/?xl/worksheets/sheet\d+\.xml$").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

fn is_kept_part(name: &str) -> bool {
    is_read_as_worksheet(name)
        || KEPT_RE
            .get_or_init(|| {
                Regex::new(concat!(
                    r"^/?(\[Content_Types\]\.xml|_rels/\.rels|docProps/(?:app|core)\.xml|",
                    r"xl/_rels/workbook\.xml\.rels|xl/styles\.xml|xl/theme/theme\d+\.xml|",
                    r"xl/workbook\.xml|xl/sharedStrings\.xml|xl/worksheets/sheet\d+\.xml)$"
                ))
                .ok()
            })
            .as_ref()
            .is_some_and(|re| re.is_match(name))
}

fn check_counted_part(
    files: &BTreeMap<String, Vec<u8>>,
    target: &str,
    limit: usize,
) -> Result<(), ExamError> {
    let mut count = 0_usize;
    for (name, bytes) in files {
        if strip_leading_slash(name) == target {
            assert_well_formed(bytes, |_| {
                count += 1;
                if count > limit {
                    return Err(ExamError::bad_request(OFFLINE_LIMITS.message));
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn strip_parts(
    files: &mut BTreeMap<String, Vec<u8>>,
    names: &[String],
    drop_names: &[&str],
) -> Result<(), ExamError> {
    for name in names {
        if let Some(data) = files.get(name) {
            let cleaned = strip_layout(data, drop_names)?;
            files.insert(name.clone(), cleaned);
        }
    }
    Ok(())
}

pub(super) fn prepare_offline_xlsx(bytes: &[u8]) -> Result<Vec<u8>, ExamError> {
    let mut files = inflate_archive(
        bytes,
        &DEFAULT_XML_BUDGET,
        is_kept_part,
        Some(&OFFLINE_LIMITS),
    )?;
    if files
        .keys()
        .any(|name| is_read_as_worksheet(name) && !is_worksheet(name))
    {
        return Err(ExamError::bad_request(UNREADABLE_XLSX));
    }
    let sheets: Vec<String> = files.keys().filter(|n| is_worksheet(n)).cloned().collect();
    let books: Vec<String> = files
        .keys()
        .filter(|n| strip_leading_slash(n) == "xl/workbook.xml")
        .cloned()
        .collect();
    for name in &books {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |_| Ok(()))?;
        }
    }
    validate_package_rels(&files)?;
    check_counted_part(&files, "xl/sharedStrings.xml", MAX_STRING_ELEMENTS)?;
    check_counted_part(&files, "xl/styles.xml", MAX_STYLE_ELEMENTS)?;
    let mut tally = OfflineSheetTally::default();
    for name in &sheets {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |local| tally_sheet_open(local, &mut tally))?;
        }
    }
    strip_parts(&mut files, &sheets, LAYOUT_TAGS)?;
    strip_parts(&mut files, &books, BOOK_LAYOUT)?;
    rebuild_archive(&files)
}
