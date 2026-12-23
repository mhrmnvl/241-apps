use std::collections::{BTreeMap, HashMap};

use platform_core::error::AppError;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::modules::question_imports::docx_reader::numbering::NumberingInfo;
use crate::modules::question_imports::docx_reader::ooxml::{
    attr_by_local, decode_general_ref, find_part, is_skipped_container, is_word_tag, local_name,
    vml_image_rel_id,
};
use crate::modules::question_imports::docx_reader::style::{
    ParaScope, ParaState, RunStyle, Segment,
};
use crate::modules::question_imports::docx_reader::{
    DocBlock, DocxDocument, ImageCollector, TableAcc, UNREADABLE_DOCX,
};

struct BodyWalker<'a> {
    parts: &'a BTreeMap<String, Vec<u8>>,
    rels: &'a HashMap<String, String>,
    numbering: &'a NumberingInfo,
    images: ImageCollector,
    tbl: TableAcc,
    blocks: Vec<DocBlock>,
    skip_depth: usize,
    para: ParaState,
}

impl BodyWalker<'_> {
    fn on_start(&mut self, e: &BytesStart<'_>, empty: bool) -> Result<(), AppError> {
        let raw = e.name().into_inner();
        let local = local_name(raw);
        if self.skip_depth > 0 {
            self.skip_depth += usize::from(!empty);
            return Ok(());
        }
        if is_skipped_container(local) {
            self.skip_depth = usize::from(!empty);
            return Ok(());
        }
        if matches!(self.para.scope, ParaScope::Para | ParaScope::Run) {
            match local {
                "blip" => return self.collect_image(attr_by_local(e, "embed")),
                "imagedata" => return self.collect_image(vml_image_rel_id(e, self.rels)),
                _ => {}
            }
        }
        if !is_word_tag(raw) {
            return Ok(());
        }
        match local {
            "tbl" | "p" if self.para.in_para() => self.skip_depth = usize::from(!empty),
            "tbl" => self.tbl.enter(empty),
            "tr" if self.tbl.depth == 1 => self.tbl.cur_row.clear(),
            "tc" if self.tbl.depth == 1 => self.tbl.cur_cell.clear(),
            "p" => {
                self.para.reset();
                self.para.scope = if empty {
                    ParaScope::Outside
                } else {
                    ParaScope::Para
                };
            }
            _ if self.para.in_para() => self.on_para_tag(local, e, empty),
            _ => {}
        }
        Ok(())
    }

    fn on_para_tag(&mut self, local: &str, e: &BytesStart<'_>, empty: bool) {
        match self.para.scope {
            ParaScope::Para => match local {
                "pPr" if !empty => self.para.scope = ParaScope::PPr,
                "r" => {
                    self.para.style = RunStyle::default();
                    if !empty {
                        self.para.scope = ParaScope::Run;
                    }
                }
                _ => {}
            },
            ParaScope::PPr if local == "numPr" && !empty => self.para.scope = ParaScope::NumPr,
            ParaScope::NumPr => match local {
                "numId" => self.para.num_id = attr_by_local(e, "val"),
                "ilvl" => self.para.ilvl = attr_by_local(e, "val"),
                _ => {}
            },
            ParaScope::Run => self.on_run_tag(local, empty),
            ParaScope::RPr => self.para.style.apply_rpr_tag(local, e),
            ParaScope::Outside | ParaScope::PPr | ParaScope::Text => {}
        }
    }

    fn on_run_tag(&mut self, local: &str, empty: bool) {
        match local {
            "rPr" if !empty => self.para.scope = ParaScope::RPr,
            "t" if !empty => self.para.scope = ParaScope::Text,
            "tab" => self.para.push_text(" "),
            "br" | "cr" => self.para.segments.push(Segment::Break),
            _ => {}
        }
    }

    fn collect_image(&mut self, rel_id: Option<String>) -> Result<(), AppError> {
        let Some(target) = rel_id.and_then(|rid| self.rels.get(&rid)) else {
            return Ok(());
        };
        let Some(bytes) = find_part(self.parts, target) else {
            return Ok(());
        };
        let id = self.images.register(bytes)?;
        self.para.segments.push(Segment::Image(id.to_string()));
        Ok(())
    }

    fn on_end(&mut self, raw: &str) {
        if self.skip_depth > 0 {
            self.skip_depth -= 1;
            return;
        }
        if !is_word_tag(raw) {
            return;
        }
        match local_name(raw) {
            "t" if self.para.scope == ParaScope::Text => self.para.scope = ParaScope::Run,
            "rPr" if self.para.scope == ParaScope::RPr => self.para.scope = ParaScope::Run,
            "r" if self.para.scope == ParaScope::Run => self.para.scope = ParaScope::Para,
            "pPr" if self.para.scope == ParaScope::PPr => self.para.scope = ParaScope::Para,
            "numPr" if self.para.scope == ParaScope::NumPr => self.para.scope = ParaScope::PPr,
            "p" if self.para.in_para() && self.tbl.depth > 0 => {
                self.para.flush_into_cell(&mut self.tbl.cur_cell);
            }
            "p" if self.para.in_para() => self
                .para
                .flush_into_blocks(self.numbering, &mut self.blocks),
            "tc" if self.tbl.depth == 1 => {
                self.tbl
                    .cur_row
                    .push(std::mem::take(&mut self.tbl.cur_cell));
            }
            "tr" if self.tbl.depth == 1 => {
                self.tbl
                    .cur_table
                    .push(std::mem::take(&mut self.tbl.cur_row));
            }
            "tbl" => self.tbl.exit(),
            _ => {}
        }
    }
}

pub(super) fn parse_document_body(
    parts: &BTreeMap<String, Vec<u8>>,
    rels: &HashMap<String, String>,
    numbering: &NumberingInfo,
) -> Result<DocxDocument, AppError> {
    let raw = find_part(parts, "word/document.xml")
        .ok_or_else(|| AppError::bad_request(UNREADABLE_DOCX))?;
    let xml = std::str::from_utf8(raw).map_err(|_| AppError::bad_request(UNREADABLE_DOCX))?;
    let mut reader = Reader::from_str(xml);
    let mut walker = BodyWalker {
        parts,
        rels,
        numbering,
        images: ImageCollector::default(),
        tbl: TableAcc::default(),
        blocks: Vec::new(),
        skip_depth: 0,
        para: ParaState::default(),
    };
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => walker.on_start(&e, false)?,
            Ok(Event::Empty(e)) => walker.on_start(&e, true)?,
            Ok(Event::End(e)) => walker.on_end(e.name().into_inner()),
            Ok(Event::Text(t))
                if walker.skip_depth == 0 && walker.para.scope == ParaScope::Text =>
            {
                walker.para.push_text(t.as_ref());
            }
            Ok(Event::CData(c))
                if walker.skip_depth == 0 && walker.para.scope == ParaScope::Text =>
            {
                walker.para.push_text(c.as_ref());
            }
            Ok(Event::GeneralRef(g))
                if walker.skip_depth == 0 && walker.para.scope == ParaScope::Text =>
            {
                if let Some(decoded) = decode_general_ref(&g) {
                    walker.para.push_text(&decoded);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(AppError::bad_request(UNREADABLE_DOCX)),
        }
    }
    Ok(DocxDocument {
        tables: walker.tbl.tables,
        blocks: walker.blocks,
        images: walker.images.into_vec(),
    })
}
