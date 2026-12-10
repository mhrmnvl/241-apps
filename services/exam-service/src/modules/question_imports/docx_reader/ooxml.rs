use std::collections::{BTreeMap, HashMap, HashSet};

use quick_xml::Reader;
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};

use crate::error::ExamError;
use crate::modules::question_imports::docx_reader::UNREADABLE_DOCX;

pub(super) fn local_name(full: &str) -> &str {
    full.rsplit_once(':').map_or(full, |(_, local)| local)
}

pub(super) fn is_skipped_container(local: &str) -> bool {
    matches!(
        local,
        "Fallback" | "del" | "instrText" | "tblPr" | "tblGrid" | "trPr" | "tcPr"
    )
}

pub(super) fn attr_by_local(e: &BytesStart<'_>, target: &str) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target {
            return quick_xml::escape::unescape(attr.value.as_ref())
                .ok()
                .map(std::borrow::Cow::into_owned);
        }
    }
    None
}

pub(super) fn decode_general_ref(eref: &BytesRef<'_>) -> Option<String> {
    if let Ok(Some(ch)) = eref.resolve_char_ref() {
        return Some(ch.to_string());
    }
    resolve_xml_entity(eref.as_ref()).map(str::to_owned)
}

pub(super) fn normalize_word_target(target: &str) -> String {
    let raw = if let Some(abs) = target.strip_prefix('/') {
        abs.to_owned()
    } else {
        format!("word/{target}")
    };
    let mut stack: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    stack.join("/")
}

pub(super) fn find_part<'a>(parts: &'a BTreeMap<String, Vec<u8>>, path: &str) -> Option<&'a [u8]> {
    if let Some(exact) = parts.get(path) {
        return Some(exact.as_slice());
    }
    let wanted = path.to_ascii_lowercase();
    parts
        .iter()
        .find(|(k, _)| k.strip_prefix('/').unwrap_or(k).to_ascii_lowercase() == wanted)
        .map(|(_, v)| v.as_slice())
}

pub(super) fn parse_image_rels(
    parts: &BTreeMap<String, Vec<u8>>,
) -> Result<HashMap<String, String>, ExamError> {
    let Some(raw) = find_part(parts, "word/_rels/document.xml.rels") else {
        return Ok(HashMap::new());
    };
    let xml = std::str::from_utf8(raw).map_err(|_| ExamError::bad_request(UNREADABLE_DOCX))?;
    let mut reader = Reader::from_str(xml);
    let mut rels = HashMap::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e))
                if local_name(e.name().as_ref()) == "Relationship" =>
            {
                let external = attr_by_local(&e, "TargetMode")
                    .is_some_and(|m| m.eq_ignore_ascii_case("external"));
                if external {
                    continue;
                }
                let is_image = attr_by_local(&e, "Type").is_some_and(|t| t.ends_with("/image"));
                if is_image
                    && let (Some(id), Some(target)) =
                        (attr_by_local(&e, "Id"), attr_by_local(&e, "Target"))
                {
                    rels.insert(id, normalize_word_target(&target));
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(ExamError::bad_request(UNREADABLE_DOCX)),
        }
    }
    Ok(rels)
}

#[derive(Default)]
pub(super) struct NumberingInfo {
    has_file: bool,
    num_to_abstract: HashMap<String, String>,
    none_levels: HashSet<(String, String)>,
}

impl NumberingInfo {
    pub(super) fn parse(parts: &BTreeMap<String, Vec<u8>>) -> Result<Self, ExamError> {
        let Some(raw) = find_part(parts, "word/numbering.xml") else {
            return Ok(Self::default());
        };
        let xml = std::str::from_utf8(raw).map_err(|_| ExamError::bad_request(UNREADABLE_DOCX))?;
        let mut reader = Reader::from_str(xml);
        let mut info = Self {
            has_file: true,
            ..Self::default()
        };
        let mut cur_abstract: Option<String> = None;
        let mut cur_ilvl: Option<String> = None;
        let mut cur_num: Option<String> = None;
        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => {
                    info.on_open(&e, &mut cur_abstract, &mut cur_ilvl, &mut cur_num);
                }
                Ok(Event::Empty(e)) => {
                    info.on_open(&e, &mut cur_abstract, &mut cur_ilvl, &mut cur_num);
                    if local_name(e.name().as_ref()) == "lvl" {
                        cur_ilvl = None;
                    }
                }
                Ok(Event::End(e)) => match local_name(e.name().as_ref()) {
                    "abstractNum" => {
                        cur_abstract = None;
                        cur_ilvl = None;
                    }
                    "lvl" => cur_ilvl = None,
                    "num" => cur_num = None,
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Ok(_) => {}
                Err(_) => return Err(ExamError::bad_request(UNREADABLE_DOCX)),
            }
        }
        Ok(info)
    }

    fn on_open(
        &mut self,
        e: &BytesStart<'_>,
        cur_abstract: &mut Option<String>,
        cur_ilvl: &mut Option<String>,
        cur_num: &mut Option<String>,
    ) {
        match local_name(e.name().as_ref()) {
            "abstractNum" => *cur_abstract = attr_by_local(e, "abstractNumId"),
            "lvl" => *cur_ilvl = attr_by_local(e, "ilvl"),
            "numFmt" => {
                if attr_by_local(e, "val").as_deref() == Some("none")
                    && let (Some(abs), Some(lvl)) = (cur_abstract.as_ref(), cur_ilvl.as_ref())
                {
                    self.none_levels.insert((abs.clone(), lvl.clone()));
                }
            }
            "num" => *cur_num = attr_by_local(e, "numId"),
            "abstractNumId" => {
                if let (Some(num_id), Some(abs_id)) = (cur_num.as_ref(), attr_by_local(e, "val")) {
                    self.num_to_abstract.insert(num_id.clone(), abs_id);
                }
            }
            _ => {}
        }
    }

    pub(super) fn is_list(&self, num_id: &str, ilvl: &str) -> bool {
        if num_id.is_empty() || num_id == "0" {
            return false;
        }
        if !self.has_file {
            return true;
        }
        let Some(abs_id) = self.num_to_abstract.get(num_id) else {
            return false;
        };
        !self
            .none_levels
            .contains(&(abs_id.clone(), ilvl.to_owned()))
    }
}
