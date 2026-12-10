use std::sync::OnceLock;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};
use regex::Regex;

use crate::error::ExamError;
use crate::modules::question_imports::xlsx_guard::{TOO_MANY_CELLS, UNREADABLE_XLSX, WIDE_MERGE};

const MAX_CELLS: usize = 20_000;
const MAX_ROWS: usize = 2_000;
const MAX_SHEET_ELEMENTS: usize = 60_000;
const MAX_MERGED_CELLS: usize = 5_000;
const MAX_MERGE_ROW: usize = 2_000;

static MERGE_REF_RE: OnceLock<Option<Regex>> = OnceLock::new();

#[derive(Default)]
pub(super) struct SheetTally {
    elements: usize,
    cells: usize,
    rows: usize,
    merged: usize,
}

fn local_name_str<'a>(e: &'a BytesStart<'a>) -> Result<&'a str, ExamError> {
    let full: &str = e.name().into_inner();
    if full
        .bytes()
        .any(|b| b == b'<' || b == b'>' || b.is_ascii_whitespace())
    {
        return Err(ExamError::bad_request(UNREADABLE_XLSX));
    }
    Ok(full.rsplit_once(':').map_or(full, |(_, local)| local))
}

fn validate_attrs(e: &BytesStart<'_>) -> Result<Option<String>, ExamError> {
    let mut merge_ref = None;
    for attr in e.attributes() {
        let attr = attr.map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
        let key: &str = attr.key.as_ref();
        if key.bytes().any(|b| b == b'<' || b == b'>') {
            return Err(ExamError::bad_request(UNREADABLE_XLSX));
        }
        let val = quick_xml::escape::unescape(attr.value.as_ref())
            .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
        if key == "ref" {
            merge_ref = Some(val.into_owned());
        }
    }
    Ok(merge_ref)
}

pub(super) fn assert_well_formed(
    part: &[u8],
    mut on_open: impl FnMut(&str, Option<&str>) -> Result<(), ExamError>,
) -> Result<(), ExamError> {
    let xml = std::str::from_utf8(part).map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let mut reader = Reader::from_str(xml);
    let mut depth: usize = 0;
    let mut roots: usize = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if depth == 0 {
                    roots += 1;
                }
                depth += 1;
                let local = local_name_str(&e)?;
                let merge_ref = validate_attrs(&e)?;
                on_open(local, merge_ref.as_deref())?;
            }
            Ok(Event::Empty(e)) => {
                if depth == 0 {
                    roots += 1;
                }
                let local = local_name_str(&e)?;
                let merge_ref = validate_attrs(&e)?;
                on_open(local, merge_ref.as_deref())?;
            }
            Ok(Event::End(_)) => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| ExamError::bad_request(UNREADABLE_XLSX))?;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(ExamError::bad_request(UNREADABLE_XLSX)),
        }
    }
    if depth != 0 || roots != 1 {
        return Err(ExamError::bad_request(UNREADABLE_XLSX));
    }
    Ok(())
}

fn merged_area(ref_str: &str) -> Result<usize, ExamError> {
    let re =
        MERGE_REF_RE.get_or_init(|| Regex::new(r"^([A-Z])(\d{1,4})(?::([A-Z])(\d{1,4}))?$").ok());
    let Some(caps) = re.as_ref().and_then(|r| r.captures(ref_str)) else {
        return Err(ExamError::bad_request(WIDE_MERGE));
    };
    let from_col = caps[1].as_bytes()[0];
    let from_row: usize = caps[2]
        .parse()
        .map_err(|_| ExamError::bad_request(WIDE_MERGE))?;
    let to_col = caps.get(3).map_or(from_col, |m| m.as_str().as_bytes()[0]);
    let to_row: usize = caps
        .get(4)
        .map_or(Ok(from_row), |m| m.as_str().parse())
        .map_err(|_| ExamError::bad_request(WIDE_MERGE))?;
    if from_row.min(to_row) < 1 || from_row.max(to_row) > MAX_MERGE_ROW {
        return Err(ExamError::bad_request(WIDE_MERGE));
    }
    Ok((usize::from(from_col.abs_diff(to_col)) + 1) * (from_row.abs_diff(to_row) + 1))
}

pub(super) fn tally_sheet_open(
    local: &str,
    merge_ref: Option<&str>,
    tally: &mut SheetTally,
) -> Result<(), ExamError> {
    tally.elements += 1;
    match local {
        "c" => tally.cells += 1,
        "row" => tally.rows += 1,
        "mergeCell" => tally.merged += merged_area(merge_ref.unwrap_or(""))?,
        _ => {}
    }
    if tally.elements > MAX_SHEET_ELEMENTS || tally.cells > MAX_CELLS || tally.rows > MAX_ROWS {
        return Err(ExamError::bad_request(TOO_MANY_CELLS));
    }
    if tally.merged > MAX_MERGED_CELLS {
        return Err(ExamError::bad_request(WIDE_MERGE));
    }
    Ok(())
}

pub(super) fn strip_layout(part: &[u8], drop_names: &[&str]) -> Result<Vec<u8>, ExamError> {
    let xml = std::str::from_utf8(part).map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let mut reader = Reader::from_str(xml);
    let mut writer = Writer::new(Vec::with_capacity(part.len()));
    let mut skip_depth: usize = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if skip_depth > 0 {
                    skip_depth += 1;
                } else if drop_names.contains(&local_name_str(&e)?) {
                    skip_depth = 1;
                } else {
                    writer
                        .write_event(Event::Start(e))
                        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
                }
            }
            Ok(Event::Empty(e)) => {
                if skip_depth == 0 && !drop_names.contains(&local_name_str(&e)?) {
                    writer
                        .write_event(Event::Empty(e))
                        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
                }
            }
            Ok(Event::End(e)) => {
                if skip_depth > 0 {
                    skip_depth -= 1;
                } else {
                    writer
                        .write_event(Event::End(e))
                        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
                }
            }
            Ok(Event::Eof) => break,
            Ok(other) => {
                if skip_depth == 0 {
                    writer
                        .write_event(other)
                        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
                }
            }
            Err(_) => return Err(ExamError::bad_request(UNREADABLE_XLSX)),
        }
    }
    Ok(writer.into_inner())
}
