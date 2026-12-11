use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};

use crate::error::ExamError;

use super::{RAW_ROW_LIMIT, TOO_MANY_ROWS, UNREADABLE_XLSX};

const MAX_SHEET_ELEMENTS: usize = 60_000;

#[derive(Default)]
pub(super) struct OfflineSheetTally {
    elements: usize,
    rows: usize,
}

fn bad() -> ExamError {
    ExamError::bad_request(UNREADABLE_XLSX)
}

pub(super) fn local_name_str<'a>(e: &'a BytesStart<'a>) -> Result<&'a str, ExamError> {
    let full: &str = e.name().into_inner();
    if full
        .bytes()
        .any(|b| b == b'<' || b == b'>' || b.is_ascii_whitespace())
    {
        return Err(bad());
    }
    Ok(full.rsplit_once(':').map_or(full, |(_, local)| local))
}

fn validate_attrs(e: &BytesStart<'_>) -> Result<(), ExamError> {
    for attr in e.attributes() {
        let attr = attr.map_err(|_| bad())?;
        if attr.key.as_ref().bytes().any(|b| b == b'<' || b == b'>') {
            return Err(bad());
        }
        let _ = quick_xml::escape::unescape(attr.value.as_ref()).map_err(|_| bad())?;
    }
    Ok(())
}

pub(super) fn assert_well_formed(
    part: &[u8],
    mut on_open: impl FnMut(&str) -> Result<(), ExamError>,
) -> Result<(), ExamError> {
    let xml = std::str::from_utf8(part).map_err(|_| bad())?;
    let mut reader = Reader::from_str(xml);
    let (mut depth, mut roots) = (0_usize, 0_usize);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                roots += usize::from(depth == 0);
                depth += 1;
                let local = local_name_str(&e)?;
                validate_attrs(&e)?;
                on_open(local)?;
            }
            Ok(Event::Empty(e)) => {
                roots += usize::from(depth == 0);
                let local = local_name_str(&e)?;
                validate_attrs(&e)?;
                on_open(local)?;
            }
            Ok(Event::End(_)) => depth = depth.checked_sub(1).ok_or_else(bad)?,
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(bad()),
        }
    }
    (depth == 0 && roots == 1).then_some(()).ok_or_else(bad)
}

pub(super) fn tally_sheet_open(
    local: &str,
    tally: &mut OfflineSheetTally,
) -> Result<(), ExamError> {
    tally.elements += 1;
    if local == "row" {
        tally.rows += 1;
        if tally.rows > RAW_ROW_LIMIT {
            return Err(ExamError::bad_request(TOO_MANY_ROWS));
        }
    }
    if tally.elements > MAX_SHEET_ELEMENTS {
        return Err(ExamError::bad_request(TOO_MANY_ROWS));
    }
    Ok(())
}

pub(super) fn strip_layout(part: &[u8], drop_names: &[&str]) -> Result<Vec<u8>, ExamError> {
    let xml = std::str::from_utf8(part).map_err(|_| bad())?;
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
                    writer.write_event(Event::Start(e)).map_err(|_| bad())?;
                }
            }
            Ok(Event::Empty(e)) => {
                if skip_depth == 0 && !drop_names.contains(&local_name_str(&e)?) {
                    writer.write_event(Event::Empty(e)).map_err(|_| bad())?;
                }
            }
            Ok(Event::End(e)) => {
                if skip_depth > 0 {
                    skip_depth -= 1;
                } else {
                    writer.write_event(Event::End(e)).map_err(|_| bad())?;
                }
            }
            Ok(Event::Eof) => break,
            Ok(other) => {
                if skip_depth == 0 {
                    writer.write_event(other).map_err(|_| bad())?;
                }
            }
            Err(_) => return Err(bad()),
        }
    }
    Ok(writer.into_inner())
}
