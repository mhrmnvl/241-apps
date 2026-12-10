use std::fmt::Write as _;

use quick_xml::events::BytesStart;

use crate::modules::question_imports::docx_reader::numbering::NumberingInfo;
use crate::modules::question_imports::docx_reader::ooxml::attr_by_local;
use crate::modules::question_imports::docx_reader::{BlockKind, DocBlock};
use crate::modules::question_imports::domain::inline_latex::escape_html;
use crate::modules::question_imports::domain::validate::is_blank;

const FLAG_BOLD: u8 = 1;
const FLAG_ITALIC: u8 = 2;
const FLAG_UNDERLINE: u8 = 4;
const FLAG_STRIKE: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum VertAlign {
    #[default]
    Normal,
    Superscript,
    Subscript,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct RunStyle {
    flags: u8,
    vert: VertAlign,
}

impl RunStyle {
    fn set_flag(&mut self, mask: u8, on: bool) {
        if on {
            self.flags |= mask;
        } else {
            self.flags &= !mask;
        }
    }

    pub(super) fn apply_rpr_tag(&mut self, local: &str, e: &BytesStart<'_>) {
        match local {
            "b" => self.set_flag(FLAG_BOLD, flag_enabled(e)),
            "i" => self.set_flag(FLAG_ITALIC, flag_enabled(e)),
            "u" => self.set_flag(FLAG_UNDERLINE, flag_enabled(e)),
            "strike" => self.set_flag(FLAG_STRIKE, flag_enabled(e)),
            "vertAlign" => {
                self.vert = match attr_by_local(e, "val").as_deref() {
                    Some("superscript") => VertAlign::Superscript,
                    Some("subscript") => VertAlign::Subscript,
                    _ => VertAlign::Normal,
                };
            }
            _ => {}
        }
    }
}

pub(super) enum Segment {
    Text(RunStyle, String),
    Break,
    Image(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum ParaScope {
    #[default]
    Outside,
    Para,
    PPr,
    NumPr,
    Run,
    RPr,
    Text,
}

#[derive(Default)]
pub(super) struct ParaState {
    pub(super) scope: ParaScope,
    pub(super) num_id: Option<String>,
    pub(super) ilvl: Option<String>,
    pub(super) style: RunStyle,
    pub(super) segments: Vec<Segment>,
}

impl ParaState {
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(super) fn in_para(&self) -> bool {
        self.scope != ParaScope::Outside
    }

    pub(super) fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some(Segment::Text(prev_style, prev_text)) = self.segments.last_mut()
            && *prev_style == self.style
        {
            prev_text.push_str(text);
            return;
        }
        self.segments
            .push(Segment::Text(self.style, text.to_owned()));
    }

    pub(super) fn render_lines(&self) -> Vec<String> {
        let mut lines = vec![String::new()];
        for seg in &self.segments {
            match seg {
                Segment::Break => lines.push(String::new()),
                Segment::Image(id) => {
                    if let Some(last) = lines.last_mut() {
                        let _ = write!(last, r#"<img data-file-id="{id}">"#);
                    }
                }
                Segment::Text(style, raw) => {
                    if let Some(last) = lines.last_mut() {
                        last.push_str(&format_styled_text(*style, raw));
                    }
                }
            }
        }
        lines
    }
    pub(super) fn flush_into_cell(&mut self, cell: &mut String) {
        let joined = self.render_lines().join("<br>");
        if !joined.is_empty() {
            cell.push_str("<p>");
            cell.push_str(&joined);
            cell.push_str("</p>");
        }
        self.reset();
    }

    pub(super) fn flush_into_blocks(
        &mut self,
        numbering: &NumberingInfo,
        blocks: &mut Vec<DocBlock>,
    ) {
        let is_item = self
            .num_id
            .as_deref()
            .is_some_and(|id| numbering.is_list(id, self.ilvl.as_deref().unwrap_or("0")));
        let mut first = true;
        for raw_line in self.render_lines() {
            let norm = raw_line.replace('\u{00a0}', " ");
            if is_blank(&norm) {
                continue;
            }
            let kind = if first && is_item {
                BlockKind::Item
            } else {
                BlockKind::Paragraph
            };
            blocks.push(DocBlock {
                kind,
                html: norm.trim().to_owned(),
            });
            first = false;
        }
        self.reset();
    }
}

fn format_styled_text(style: RunStyle, raw: &str) -> String {
    let mut html = escape_html(raw);
    if style.vert == VertAlign::Superscript {
        html = format!("<sup>{html}</sup>");
    } else if style.vert == VertAlign::Subscript {
        html = format!("<sub>{html}</sub>");
    }
    if style.flags & FLAG_STRIKE != 0 {
        html = format!("<s>{html}</s>");
    }
    if style.flags & FLAG_UNDERLINE != 0 {
        html = format!("<u>{html}</u>");
    }
    if style.flags & FLAG_ITALIC != 0 {
        html = format!("<em>{html}</em>");
    }
    if style.flags & FLAG_BOLD != 0 {
        html = format!("<strong>{html}</strong>");
    }
    html
}

fn flag_enabled(e: &BytesStart<'_>) -> bool {
    !matches!(
        attr_by_local(e, "val").as_deref(),
        Some("0" | "false" | "FALSE" | "none")
    )
}
