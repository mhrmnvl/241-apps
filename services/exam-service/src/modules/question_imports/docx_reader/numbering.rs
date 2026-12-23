use std::collections::{BTreeMap, HashMap, HashSet};

use platform_core::error::AppError;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::modules::question_imports::docx_reader::UNREADABLE_DOCX;
use crate::modules::question_imports::docx_reader::ooxml::{attr_by_local, find_part, local_name};

#[derive(Default)]
pub(super) struct NumberingInfo {
    has_file: bool,
    num_to_abstract: HashMap<String, String>,
    none_levels: HashSet<(String, String)>,
}

impl NumberingInfo {
    pub(super) fn parse(parts: &BTreeMap<String, Vec<u8>>) -> Result<Self, AppError> {
        let Some(raw) = find_part(parts, "word/numbering.xml") else {
            return Ok(Self::default());
        };
        let xml = std::str::from_utf8(raw).map_err(|_| AppError::bad_request(UNREADABLE_DOCX))?;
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
                Err(_) => return Err(AppError::bad_request(UNREADABLE_DOCX)),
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
