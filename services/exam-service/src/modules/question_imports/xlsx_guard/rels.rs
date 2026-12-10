use std::collections::{BTreeMap, HashMap};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::error::ExamError;
use crate::modules::question_imports::xlsx_guard::{
    UNREADABLE_XLSX, is_worksheet, strip_leading_slash,
};

struct RelEntry {
    id: String,
    kind: String,
    target: String,
    external: bool,
}

fn bad() -> ExamError {
    ExamError::bad_request(UNREADABLE_XLSX)
}

fn local_name(full: &str) -> &str {
    full.rsplit_once(':').map_or(full, |(_, local)| local)
}

fn has_part(files: &BTreeMap<String, Vec<u8>>, normalized: &str) -> bool {
    files.keys().any(|k| strip_leading_slash(k) == normalized)
}

fn resolve_internal(base_dir: &str, rel: &RelEntry) -> Option<String> {
    if rel.external
        || rel.target.is_empty()
        || rel.target.contains('\\')
        || rel.target.contains(':')
    {
        return None;
    }
    let raw = rel
        .target
        .strip_prefix('/')
        .map_or_else(|| format!("{base_dir}{}", rel.target), str::to_owned);
    let mut stack = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop()?;
            }
            other => stack.push(other),
        }
    }
    (!stack.is_empty()).then(|| stack.join("/"))
}

fn visit_open_tags(
    part: &[u8],
    mut on_tag: impl FnMut(&BytesStart<'_>) -> Result<(), ExamError>,
) -> Result<(), ExamError> {
    let xml = std::str::from_utf8(part).map_err(|_| bad())?;
    let mut reader = Reader::from_str(xml);
    let (mut depth, mut roots) = (0_usize, 0_usize);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                roots += usize::from(depth == 0);
                depth += 1;
                on_tag(&e)?;
            }
            Ok(Event::Empty(e)) => {
                roots += usize::from(depth == 0);
                on_tag(&e)?;
            }
            Ok(Event::End(_)) => depth = depth.checked_sub(1).ok_or_else(bad)?,
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(bad()),
        }
    }
    (depth == 0 && roots == 1).then_some(()).ok_or_else(bad)
}

fn parse_rel_attrs(e: &BytesStart<'_>) -> Result<RelEntry, ExamError> {
    let (mut id, mut kind, mut target, mut external) =
        (String::new(), String::new(), String::new(), false);
    for attr in e.attributes() {
        let attr = attr.map_err(|_| bad())?;
        let val = quick_xml::escape::unescape(attr.value.as_ref()).map_err(|_| bad())?;
        match local_name(attr.key.as_ref()) {
            "Id" => id = val.into_owned(),
            "Type" => {
                kind = val
                    .rsplit_once('/')
                    .map_or(val.as_ref(), |(_, k)| k)
                    .to_ascii_lowercase();
            }
            "Target" => target = val.into_owned(),
            "TargetMode" => external = val.eq_ignore_ascii_case("external"),
            _ => {}
        }
    }
    Ok(RelEntry {
        id,
        kind,
        target,
        external,
    })
}

fn parse_rels(part: &[u8]) -> Result<Vec<RelEntry>, ExamError> {
    let mut out = Vec::new();
    visit_open_tags(part, |e| {
        if local_name(e.name().into_inner()) == "Relationship" {
            out.push(parse_rel_attrs(e)?);
        }
        Ok(())
    })?;
    Ok(out)
}

fn validate_sheet_rel(files: &BTreeMap<String, Vec<u8>>, rel: &RelEntry) -> Result<(), ExamError> {
    let resolved = resolve_internal("xl/", rel).ok_or_else(bad)?;
    (is_worksheet(&resolved) && has_part(files, &resolved))
        .then_some(())
        .ok_or_else(bad)
}

fn validate_root_rels(files: &BTreeMap<String, Vec<u8>>) -> Result<(), ExamError> {
    let mut found_book = false;
    for (name, data) in files {
        if strip_leading_slash(name) != "_rels/.rels" {
            continue;
        }
        for rel in parse_rels(data)? {
            if rel.kind != "officedocument" {
                continue;
            }
            if resolve_internal("", &rel).as_deref() != Some("xl/workbook.xml")
                || !has_part(files, "xl/workbook.xml")
            {
                return Err(bad());
            }
            found_book = true;
        }
    }
    found_book.then_some(()).ok_or_else(bad)
}

fn validate_workbook_rel(
    files: &BTreeMap<String, Vec<u8>>,
    rel: &RelEntry,
) -> Result<(), ExamError> {
    match rel.kind.as_str() {
        "worksheet" | "chartsheet" | "dialogsheet" | "xlmacrosheet" | "xlintlmacrosheet"
        | "macrosheet" => validate_sheet_rel(files, rel),
        "sharedstrings"
            if resolve_internal("xl/", rel).as_deref() != Some("xl/sharedStrings.xml") =>
        {
            Err(bad())
        }
        "styles" if resolve_internal("xl/", rel).as_deref() != Some("xl/styles.xml") => Err(bad()),
        _ => Ok(()),
    }
}

fn sheet_rel_id(e: &BytesStart<'_>) -> Result<Option<String>, ExamError> {
    let mut fallback = None;
    for attr in e.attributes() {
        let attr = attr.map_err(|_| bad())?;
        let key = attr.key.as_ref();
        if local_name(key) != "id" {
            continue;
        }
        let val = quick_xml::escape::unescape(attr.value.as_ref()).map_err(|_| bad())?;
        if key.contains(':') {
            return Ok(Some(val.into_owned()));
        }
        fallback = fallback.or_else(|| Some(val.into_owned()));
    }
    Ok(fallback)
}

pub(super) fn validate_package_rels(files: &BTreeMap<String, Vec<u8>>) -> Result<(), ExamError> {
    validate_root_rels(files)?;
    let mut rel_map = HashMap::new();
    for (name, data) in files {
        if strip_leading_slash(name) != "xl/_rels/workbook.xml.rels" {
            continue;
        }
        for rel in parse_rels(data)? {
            validate_workbook_rel(files, &rel)?;
            if rel_map.insert(rel.id.clone(), rel).is_some() {
                return Err(bad());
            }
        }
    }
    for (name, data) in files {
        if strip_leading_slash(name) != "xl/workbook.xml" {
            continue;
        }
        visit_open_tags(data, |e| {
            if local_name(e.name().into_inner()) == "sheet" {
                let rel_id = sheet_rel_id(e)?.ok_or_else(bad)?;
                let rel = rel_map.get(&rel_id).ok_or_else(bad)?;
                validate_sheet_rel(files, rel)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}
