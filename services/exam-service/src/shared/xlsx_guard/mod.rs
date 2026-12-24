mod rels;
mod xml;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use platform_core::error::AppError;
use regex::Regex;

use crate::shared::archive_guard::{ArchiveLimits, XmlBudget, inflate_archive, rebuild_archive};

use self::rels::validate_package_rels;
use self::xml::{assert_well_formed, strip_layout};

pub(crate) const UNREADABLE_XLSX: &str = "INVALID_EXCEL_FILE";

static READ_AS_WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static KEPT_RE: OnceLock<Option<Regex>> = OnceLock::new();

pub(crate) struct CountedPartLimit<'a> {
    pub part: &'a str,
    pub max_elements: usize,
    pub code: &'a str,
}

pub(crate) struct XlsxGuardConfig<'a> {
    pub xml_budget: &'a XmlBudget,
    pub archive_limits: Option<&'a ArchiveLimits>,
    pub max_worksheets: Option<(usize, &'a str)>,
    pub max_worksheet_bytes: Option<(usize, &'a str)>,
    pub counted_parts: &'a [CountedPartLimit<'a>],
    pub sheet_layout_drop: &'a [&'a str],
    pub book_layout_drop: &'a [&'a str],
}

pub(crate) fn strip_leading_slash(name: &str) -> &str {
    name.strip_prefix('/').unwrap_or(name)
}

pub(crate) fn is_read_as_worksheet(name: &str) -> bool {
    READ_AS_WS_RE
        .get_or_init(|| Regex::new(r"(?i)xl/worksheets/sheet\d+\.xml").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

pub(crate) fn is_worksheet(name: &str) -> bool {
    WS_RE
        .get_or_init(|| Regex::new(r"^/?xl/worksheets/sheet\d+\.xml$").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

pub(crate) fn is_kept_part(name: &str) -> bool {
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
    limit: &CountedPartLimit<'_>,
) -> Result<(), AppError> {
    let mut count = 0_usize;
    for (name, bytes) in files {
        if strip_leading_slash(name) == limit.part {
            assert_well_formed(bytes, |_, _| {
                count += 1;
                if count > limit.max_elements {
                    return Err(AppError::bad_request(limit.code));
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
) -> Result<(), AppError> {
    for name in names {
        if let Some(data) = files.get(name) {
            let cleaned = strip_layout(data, drop_names)?;
            files.insert(name.clone(), cleaned);
        }
    }
    Ok(())
}

fn check_sheet_limits(
    files: &BTreeMap<String, Vec<u8>>,
    sheets: &[String],
    config: &XlsxGuardConfig<'_>,
) -> Result<(), AppError> {
    if let Some((max_sheets, code)) = config.max_worksheets
        && sheets.len() > max_sheets
    {
        return Err(AppError::bad_request(code));
    }
    if let Some((max_bytes, code)) = config.max_worksheet_bytes {
        let total_bytes: usize = sheets
            .iter()
            .filter_map(|n| files.get(n))
            .map(Vec::len)
            .sum();
        if total_bytes > max_bytes {
            return Err(AppError::bad_request(code));
        }
    }
    Ok(())
}

pub(crate) fn sanitize_xlsx(
    bytes: &[u8],
    config: &XlsxGuardConfig<'_>,
    mut on_sheet_open: impl FnMut(&str, Option<&str>) -> Result<(), AppError>,
) -> Result<Vec<u8>, AppError> {
    let mut files = inflate_archive(
        bytes,
        config.xml_budget,
        is_kept_part,
        config.archive_limits,
    )?;
    if files
        .keys()
        .any(|name| is_read_as_worksheet(name) && !is_worksheet(name))
    {
        return Err(AppError::bad_request(UNREADABLE_XLSX));
    }
    let sheets: Vec<String> = files.keys().filter(|n| is_worksheet(n)).cloned().collect();
    check_sheet_limits(&files, &sheets, config)?;
    let books: Vec<String> = files
        .keys()
        .filter(|n| strip_leading_slash(n) == "xl/workbook.xml")
        .cloned()
        .collect();
    for name in &books {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |_, _| Ok(()))?;
        }
    }
    validate_package_rels(&files)?;
    for limit in config.counted_parts {
        check_counted_part(&files, limit)?;
    }
    for name in &sheets {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |local, mref| on_sheet_open(local, mref))?;
        }
    }
    strip_parts(&mut files, &sheets, config.sheet_layout_drop)?;
    strip_parts(&mut files, &books, config.book_layout_drop)?;
    rebuild_archive(&files)
}
