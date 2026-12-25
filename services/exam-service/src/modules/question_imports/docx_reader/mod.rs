mod body;
mod numbering;
mod ooxml;
mod style;

use std::collections::{BTreeMap, HashMap};

use platform_core::error::AppError;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::modules::question_imports::docx_reader::body::parse_document_body;
use crate::modules::question_imports::docx_reader::numbering::NumberingInfo;
use crate::modules::question_imports::docx_reader::ooxml::parse_image_rels;
use crate::modules::question_imports::domain::{IMPORT_MAX_IMAGE_BYTES, IMPORT_MAX_IMAGES};

pub(super) const UNREADABLE_DOCX: &str = "INVALID_WORD_FILE";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BlockKind {
    Paragraph,
    Item,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DocBlock {
    pub kind: BlockKind,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ExtractedImage {
    pub placeholder_id: Uuid,
    pub sha256_hex: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DocxDocument {
    pub tables: Vec<Vec<Vec<String>>>,
    pub blocks: Vec<DocBlock>,
    pub images: Vec<ExtractedImage>,
}

#[derive(Default)]
struct TableAcc {
    depth: usize,
    tables: Vec<Vec<Vec<String>>>,
    cur_table: Vec<Vec<String>>,
    cur_row: Vec<String>,
    cur_cell: String,
}

impl TableAcc {
    fn enter(&mut self, empty: bool) {
        if empty {
            if self.depth == 0 {
                self.tables.push(Vec::new());
            }
            return;
        }
        self.depth += 1;
        if self.depth == 1 {
            self.cur_table.clear();
        }
    }

    fn exit(&mut self) {
        if self.depth == 1 {
            self.tables.push(std::mem::take(&mut self.cur_table));
        }
        self.depth = self.depth.saturating_sub(1);
    }
}

#[derive(Default)]
struct ImageCollector {
    seen: HashMap<String, Uuid>,
    total_bytes: usize,
    images: Vec<ExtractedImage>,
}

impl ImageCollector {
    fn register(&mut self, bytes: &[u8]) -> Result<Uuid, AppError> {
        let digest = Sha256::digest(bytes);
        let hex = hex_lower(&digest);
        if let Some(&existing) = self.seen.get(&hex) {
            return Ok(existing);
        }
        if self.seen.len() >= IMPORT_MAX_IMAGES {
            return Err(AppError::bad_request("TOO_MANY_IMAGES").with("max", 100));
        }
        self.total_bytes = self.total_bytes.saturating_add(bytes.len());
        if self.total_bytes > IMPORT_MAX_IMAGE_BYTES {
            return Err(AppError::bad_request("IMAGES_TOO_LARGE").with("maxMb", 20));
        }
        let mut uuid_bytes = [0_u8; 16];
        uuid_bytes.copy_from_slice(&digest[..16]);
        let placeholder_id = Uuid::from_bytes(uuid_bytes);
        self.seen.insert(hex.clone(), placeholder_id);
        self.images.push(ExtractedImage {
            placeholder_id,
            sha256_hex: hex,
            bytes: bytes.to_vec(),
        });
        Ok(placeholder_id)
    }

    fn into_vec(self) -> Vec<ExtractedImage> {
        self.images
    }
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(char::from(HEX[usize::from(b >> 4)]));
        out.push(char::from(HEX[usize::from(b & 0x0F)]));
    }
    out
}

pub(super) fn read_docx_parts(parts: &BTreeMap<String, Vec<u8>>) -> Result<DocxDocument, AppError> {
    let rels = parse_image_rels(parts)?;
    let numbering = NumberingInfo::parse(parts)?;
    parse_document_body(parts, &rels, &numbering)
}

pub(super) fn is_docx_kept_entry(name: &str) -> bool {
    let lower = name.strip_prefix('/').unwrap_or(name).to_ascii_lowercase();
    lower == "word/document.xml"
        || lower == "word/_rels/document.xml.rels"
        || lower == "word/numbering.xml"
        || lower.starts_with("word/media/")
        || lower.contains("/media/")
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const XML_HDR: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
    const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
    const PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
    const V: &str = "urn:schemas-microsoft-com:vml";

    fn sample_png(seed: u16) -> Vec<u8> {
        let mut out = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        out.extend_from_slice(&seed.to_le_bytes());
        out
    }

    fn base_parts(body: &str, images: &[(&str, Vec<u8>)]) -> BTreeMap<String, Vec<u8>> {
        use std::fmt::Write as _;

        let mut parts = BTreeMap::new();
        let mut rels = String::new();
        for (idx, (file, _)) in images.iter().enumerate() {
            let _ = write!(
                rels,
                r#"<Relationship Id="rImg{idx}" Type="{R}/image" Target="media/{file}"/>"#
            );
        }
        parts.insert(
            "word/_rels/document.xml.rels".to_owned(),
            format!(
                r#"{XML_HDR}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
            )
            .into_bytes(),
        );
        for (file, bytes) in images {
            parts.insert(format!("word/media/{file}"), bytes.clone());
        }
        parts.insert(
            "word/document.xml".to_owned(),
            format!(
                r#"{XML_HDR}<w:document xmlns:w="{W}" xmlns:r="{R}" xmlns:wp="{WP}" xmlns:a="{A}" xmlns:pic="{PIC}" xmlns:v="{V}"><w:body>{body}</w:body></w:document>"#
            )
            .into_bytes(),
        );
        parts
    }

    #[test]
    fn extracts_inline_formatting_line_breaks_vml_and_drawing_images_with_dedup() -> TestResult {
        let png = sample_png(1);
        let jpg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        let body = concat!(
            "<w:p>",
            "<w:r><w:rPr><w:b/></w:rPr><w:t>Tebal</w:t></w:r>",
            "<w:r><w:t xml:space=\"preserve\"> </w:t></w:r>",
            "<w:r><w:rPr><w:i/></w:rPr><w:t>Miring</w:t></w:r>",
            "<w:r><w:rPr><w:u w:val=\"single\"/></w:rPr><w:t>Garis</w:t></w:r>",
            "<w:r><w:rPr><w:strike/></w:rPr><w:t>Coret</w:t></w:r>",
            "<w:r><w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr><w:t>2</w:t></w:r>",
            "<w:r><w:rPr><w:vertAlign w:val=\"subscript\"/></w:rPr><w:t>0</w:t></w:r>",
            "</w:p>",
            "<w:p><w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rImg0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
            "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rImg1\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
            "<w:r><w:pict><v:shape><v:imagedata r:id=\"rImg2\"/></v:shape></w:pict></w:r></w:p>"
        );
        let parts = base_parts(
            body,
            &[("a.png", png.clone()), ("dup.png", png), ("b.jpg", jpg)],
        );
        let doc = read_docx_parts(&parts)?;
        assert_eq!(doc.blocks.len(), 2);
        assert!(doc.blocks[0].html.contains("<strong>Tebal</strong>"));
        assert!(doc.blocks[0].html.contains("<em>Miring</em>"));
        assert!(doc.blocks[0].html.contains("<u>Garis</u>"));
        assert!(doc.blocks[0].html.contains("<s>Coret</s>"));
        assert!(doc.blocks[0].html.contains("<sup>2</sup>"));
        assert!(doc.blocks[0].html.contains("<sub>0</sub>"));
        assert_eq!(doc.images.len(), 2);
        let id0 = doc.images[0].placeholder_id.to_string();
        let id1 = doc.images[1].placeholder_id.to_string();
        assert_eq!(doc.blocks[1].html.matches(&id0).count(), 2);
        assert_eq!(doc.blocks[1].html.matches(&id1).count(), 1);
        Ok(())
    }

    #[test]
    fn enforces_max_100_unique_images_and_20_mib_total_image_bytes() {
        use std::fmt::Write as _;

        let mut images = Vec::new();
        let mut drawings = String::new();
        for idx in 0..101_u16 {
            images.push((format!("i{idx}.png"), sample_png(idx)));
            let _ = write!(
                drawings,
                r#"<w:r><w:drawing><a:blip r:embed="rImg{idx}"/></w:drawing></w:r>"#
            );
        }
        let img_refs: Vec<(&str, Vec<u8>)> = images
            .iter()
            .map(|(n, b)| (n.as_str(), b.clone()))
            .collect();
        let parts = base_parts(&format!("<w:p>{drawings}</w:p>"), &img_refs);
        assert_eq!(
            read_docx_parts(&parts).err().map(|e| e.into_refusal().code),
            Some("TOO_MANY_IMAGES".to_owned())
        );

        let mut big1 = sample_png(1);
        big1.resize(11 * 1024 * 1024, 1);
        let mut big2 = sample_png(2);
        big2.resize(11 * 1024 * 1024, 2);
        let over_20 = base_parts(
            r#"<w:p><w:r><w:drawing><a:blip r:embed="rImg0"/></w:drawing></w:r><w:r><w:drawing><a:blip r:embed="rImg1"/></w:drawing></w:r></w:p>"#,
            &[("b1.png", big1), ("b2.png", big2)],
        );
        assert_eq!(
            read_docx_parts(&over_20)
                .err()
                .map(|e| e.into_refusal().code),
            Some("IMAGES_TOO_LARGE".to_owned())
        );
    }

    #[test]
    fn extracts_vml_imagedata_when_id_precedes_rel_id() -> TestResult {
        let body = concat!(
            "<w:p>",
            "<w:r><w:pict><v:shape><v:imagedata id=\"_x0000_i1025\" r:id=\"rImg0\"/></v:shape></w:pict></w:r>",
            "<w:r><w:pict><v:shape><v:imagedata id=\"_x0000_i1026\" o:relid=\"rImg1\"/></v:shape></w:pict></w:r>",
            "</w:p>"
        );
        let parts = base_parts(
            body,
            &[("a.png", sample_png(10)), ("b.png", sample_png(11))],
        );
        let doc = read_docx_parts(&parts)?;
        assert_eq!(doc.images.len(), 2);
        assert_eq!(doc.blocks.len(), 1);
        assert!(
            doc.blocks[0]
                .html
                .contains(&doc.images[0].placeholder_id.to_string())
        );
        assert!(
            doc.blocks[0]
                .html
                .contains(&doc.images[1].placeholder_id.to_string())
        );
        Ok(())
    }

    #[test]
    fn ignores_nested_textbox_and_drawingml_paragraphs_and_tables() -> TestResult {
        let body = concat!(
            "<w:p>",
            "<w:r><w:t xml:space=\"preserve\">Awal </w:t></w:r>",
            "<w:r><w:drawing><wp:inline>",
            "<wps:txbx><w:txbxContent><w:p><w:r><w:t>kotak</w:t></w:r></w:p></w:txbxContent></wps:txbx>",
            "<a:txBody><a:p><a:r><a:t>draw</a:t></a:r></a:p></a:txBody>",
            "<a:tbl><a:tr><a:tc><a:p><a:r><a:t>sel</a:t></a:r></a:p></a:tc></a:tr></a:tbl>",
            "<a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rImg0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic>",
            "</wp:inline></w:drawing></w:r>",
            "<w:r><w:t xml:space=\"preserve\"> Akhir</w:t></w:r>",
            "</w:p>"
        );
        let parts = base_parts(body, &[("a.png", sample_png(20))]);
        let doc = read_docx_parts(&parts)?;
        assert_eq!(doc.tables.len(), 0);
        assert_eq!(doc.images.len(), 1);
        assert_eq!(doc.blocks.len(), 1);
        let html = &doc.blocks[0].html;
        assert!(html.contains("Awal "));
        assert!(html.contains(&doc.images[0].placeholder_id.to_string()));
        assert!(html.contains(" Akhir"));
        assert!(!html.contains("kotak"));
        assert!(!html.contains("draw"));
        assert!(!html.contains("sel"));
        Ok(())
    }
}
