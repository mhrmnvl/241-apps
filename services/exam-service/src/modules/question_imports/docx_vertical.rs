mod draft;

use std::sync::OnceLock;

use regex::Regex;

use crate::modules::question_imports::docx_reader::{BlockKind, DocBlock};
use crate::modules::question_imports::docx_vertical::draft::{Draft, finish_draft, has_choices};
use crate::modules::question_imports::domain::validate::plain;
use crate::modules::question_imports::domain::vertical_lines::{
    VerticalLabel, choice_marker, read_label, section_type,
};
use crate::modules::question_imports::domain::{ImportRowIssue, ParseResult};
use crate::modules::questions::QuestionType;

pub const TABLE_IN_QUESTION: &str =
    "tabel di dalam soal belum didukung, pindahkan isinya menjadi gambar atau teks";

static UNKNOWN_SECTION_RE: OnceLock<Option<Regex>> = OnceLock::new();
static NUMBERED_RE: OnceLock<Option<Regex>> = OnceLock::new();

fn is_unknown_section(text: &str) -> bool {
    UNKNOWN_SECTION_RE
        .get_or_init(|| Regex::new(r"(?i)^bagian\b").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(text))
}

fn is_numbered_line(text: &str) -> bool {
    NUMBERED_RE
        .get_or_init(|| Regex::new(r"^\d+[.)]\s").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(text))
}

pub fn has_vertical_sections(blocks: &[DocBlock]) -> bool {
    blocks
        .iter()
        .any(|b| b.kind == BlockKind::Paragraph && section_type(&plain(&b.html)).is_some())
}

#[derive(Default)]
struct VerticalParser {
    result: ParseResult,
    active_type: Option<QuestionType>,
    order: usize,
    draft: Option<Draft>,
    orphaned: bool,
}

impl VerticalParser {
    fn close_draft(&mut self, points: Option<&str>, cut: bool) {
        if let Some(d) = self.draft.take() {
            finish_draft(&mut self.result, &d, points, cut);
        }
    }

    fn open_draft(&mut self, q_type: QuestionType, body: Vec<String>) -> &mut Draft {
        self.order += 1;
        self.draft.insert(Draft::new(self.order, q_type, body))
    }

    fn handle_label(&mut self, q_type: QuestionType, kind: VerticalLabel, value: String) {
        if self.draft.is_none() {
            self.open_draft(q_type, Vec::new());
        }
        if kind == VerticalLabel::Poin {
            self.close_draft(Some(&value), false);
            return;
        }
        if let Some(current) = self.draft.as_mut() {
            current.answering = true;
            match kind {
                VerticalLabel::Kunci => current.key = value,
                VerticalLabel::AbaikanHarakat => {
                    current.ignore_harakat = value.eq_ignore_ascii_case("ya");
                }
                VerticalLabel::Poin => {}
            }
        }
    }

    fn handle_content(&mut self, q_type: QuestionType, block: &DocBlock, text: &str) {
        let Some(current) = self.draft.as_mut() else {
            self.open_draft(q_type, vec![block.html.clone()]);
            return;
        };
        let restarts = match block.kind {
            BlockKind::Item => !has_choices(q_type) || current.answering,
            BlockKind::Paragraph => current.answering || is_numbered_line(text),
        };
        if restarts {
            let cut =
                block.kind == BlockKind::Paragraph && !current.answering && is_numbered_line(text);
            self.close_draft(None, cut);
            self.open_draft(q_type, vec![block.html.clone()]);
            return;
        }
        let is_typed = block.kind == BlockKind::Paragraph
            && has_choices(q_type)
            && choice_marker(text).is_some();
        let is_choice = has_choices(q_type) && (block.kind == BlockKind::Item || is_typed);
        if is_choice && !current.answering {
            current.choices.push(block.html.clone());
            current.choice_source.record(block.kind == BlockKind::Item);
        } else if !current.answering && current.choices.is_empty() {
            current.body.push(block.html.clone());
        } else if current.error.is_none() {
            current.error = Some("teks tidak dikenali setelah pilihan".to_owned());
        }
    }

    fn feed(&mut self, block: &DocBlock) {
        let text = plain(&block.html);
        if block.kind == BlockKind::Paragraph
            && let Some(section) = section_type(&text)
        {
            self.close_draft(None, false);
            self.active_type = Some(section);
            return;
        }
        if block.kind == BlockKind::Paragraph && is_unknown_section(&text) {
            self.close_draft(None, false);
            self.active_type = None;
            self.orphaned = false;
            self.result.errors.push(ImportRowIssue {
                row: self.order + 1,
                reason: format!("Bagian tidak dikenal: {text}"),
            });
            return;
        }
        let label = (block.kind == BlockKind::Paragraph)
            .then(|| read_label(&text))
            .flatten();
        let Some(q_type) = self.active_type else {
            if label.is_some() && !self.orphaned {
                self.orphaned = true;
                self.result.errors.push(ImportRowIssue {
                    row: 0,
                    reason: "Bagian tidak ditemukan sebelum soal".to_owned(),
                });
            }
            return;
        };
        if let Some((kind, value)) = label {
            self.handle_label(q_type, kind, value);
        } else {
            self.handle_content(q_type, block, &text);
        }
    }
}

pub fn read_vertical_questions(blocks: &[DocBlock]) -> ParseResult {
    let mut parser = VerticalParser::default();
    for block in blocks {
        parser.feed(block);
    }
    parser.close_draft(None, false);
    parser.result
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use serde_json::json;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;
    use crate::modules::question_imports::docx_table::parse_word_sheet_direct;
    use crate::modules::question_imports::domain::ImportRowIssue;
    use crate::modules::questions::QuestionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const XML_HDR: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

    fn run(lines: &[&str]) -> String {
        let joined = lines
            .iter()
            .map(|l| format!(r#"<w:t xml:space="preserve">{l}</w:t>"#))
            .collect::<Vec<_>>()
            .join("<w:br/>");
        format!("<w:r>{joined}</w:r>")
    }

    fn para(lines: &[&str]) -> String {
        format!("<w:p>{}</w:p>", run(lines))
    }

    fn item(level: u32, lines: &[&str]) -> String {
        format!(
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="1"/></w:numPr></w:pPr>{}</w:p>"#,
            run(lines)
        )
    }

    fn build_docx(body: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let numbering = format!(
            r#"{XML_HDR}<w:numbering xmlns:w="{W}"><w:abstractNum w:abstractNumId="0"><w:multiLevelType w:val="multilevel"/><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="upperLetter"/><w:lvlText w:val="%2."/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num></w:numbering>"#
        );
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            w.start_file("[Content_Types].xml", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/></Types>"#
                )
                .as_bytes(),
            )?;
            w.start_file("_rels/.rels", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>"#
                )
                .as_bytes(),
            )?;
            w.start_file("word/_rels/document.xml.rels", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{REL}/numbering" Target="numbering.xml"/></Relationships>"#
                )
                .as_bytes(),
            )?;
            w.start_file("word/numbering.xml", opts)?;
            w.write_all(numbering.as_bytes())?;
            w.start_file("word/document.xml", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<w:document xmlns:w="{W}"><w:body>{body}</w:body></w:document>"#
                )
                .as_bytes(),
            )?;
            w.finish()?;
        }
        Ok(cursor.into_inner())
    }

    fn typed_pg() -> String {
        [
            para(&["BAGIAN PG (20 soal)"]),
            para(&["1. Berapa $2+3$?"]),
            para(&["A. 4"]),
            para(&["B. 5"]),
            para(&["C. 6"]),
            para(&["D. 7"]),
            para(&["Kunci: b"]),
            para(&["Poin: 1,5"]),
            para(&["2. Ibu kota?"]),
            para(&["A. Jakarta"]),
            para(&["B. Bandung"]),
            para(&["Kunci: A"]),
            para(&["Poin: 1"]),
        ]
        .concat()
    }

    fn rest_sections() -> String {
        [
            para(&["BAGIAN PG KOMPLEKS"]),
            para(&["3. Bilangan genap"]),
            para(&["A. 2"]),
            para(&["B. 3"]),
            para(&["C. 4"]),
            para(&["Kunci: a, c"]),
            para(&["Poin: 2"]),
            para(&["BAGIAN BENAR / SALAH"]),
            para(&["4. Bumi bulat"]),
            para(&["Kunci: Benar"]),
            para(&["Poin: 1"]),
            para(&["BAGIAN ISIAN"]),
            para(&["5. Tuliskan"]),
            para(&["Kunci: كتاب | kitab"]),
            para(&["Abaikan harakat: ya"]),
            para(&["Poin: 1"]),
            para(&["BAGIAN URAIAN"]),
            para(&["6. Jelaskan"]),
            para(&["Kunci: Pedoman jawaban"]),
            para(&["Poin: 5"]),
        ]
        .concat()
    }

    #[test]
    fn parses_typed_vertical_sections_with_latex_and_harakat() -> TestResult {
        let typed =
            parse_word_sheet_direct(&build_docx(&format!("{}{}", typed_pg(), rest_sections()))?)?;
        assert_eq!(typed.sheet.errors, []);
        assert_eq!(typed.sheet.questions.len(), 6);
        assert_eq!(
            typed.sheet.questions[0].body_html,
            "Berapa <span data-latex=\"2+3\">2+3</span>?"
        );
        assert_eq!(typed.sheet.questions[0].points, 1.5);
        assert_eq!(
            typed.sheet.questions[0].content,
            json!({
                "choices": [
                    { "key": "A", "html": "4" },
                    { "key": "B", "html": "5" },
                    { "key": "C", "html": "6" },
                    { "key": "D", "html": "7" },
                ],
                "answer": { "key": "B" }
            })
        );
        Ok(())
    }

    #[test]
    fn parses_auto_choices_and_nested_auto_numbering_equivalently() -> TestResult {
        let typed =
            parse_word_sheet_direct(&build_docx(&format!("{}{}", typed_pg(), rest_sections()))?)?;
        let auto_choices = parse_word_sheet_direct(&build_docx(&format!(
            "{}{}",
            [
                para(&["BAGIAN PG"]),
                para(&["1. Berapa $2+3$?"]),
                item(0, &["4"]),
                item(0, &["5"]),
                item(0, &["6"]),
                item(0, &["7"]),
                para(&["Kunci: b"]),
                para(&["Poin: 1,5"]),
                para(&["2. Ibu kota?"]),
                item(0, &["Jakarta"]),
                item(0, &["Bandung"]),
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
            rest_sections()
        ))?)?;
        assert_eq!(auto_choices.sheet.questions, typed.sheet.questions);

        let nested_auto = parse_word_sheet_direct(&build_docx(&format!(
            "{}{}",
            [
                para(&["BAGIAN PG"]),
                item(0, &["Berapa $2+3$?"]),
                item(1, &["4"]),
                item(1, &["5"]),
                item(1, &["6"]),
                item(1, &["7"]),
                para(&["Kunci: b"]),
                para(&["Poin: 1,5"]),
                item(0, &["Ibu kota?"]),
                item(1, &["Jakarta"]),
                item(1, &["Bandung"]),
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
            rest_sections()
        ))?)?;
        assert_eq!(nested_auto.sheet.questions, typed.sheet.questions);
        Ok(())
    }

    #[test]
    fn rejects_mixed_numbering_and_handles_shift_enter_and_trailing_blank() -> TestResult {
        let mixed = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN PG"]),
                para(&["1. Soal"]),
                para(&["A. satu"]),
                item(1, &["dua"]),
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            mixed.sheet.errors,
            vec![ImportRowIssue {
                row: 1,
                reason: "Bagian PG, soal 1: pilihan tidak boleh mencampur ketikan dan penomoran otomatis"
                    .to_owned(),
            }]
        );

        let shift_enter = parse_word_sheet_direct(&build_docx(
            &[
                para(&["Bagian PG (20 soal)"]),
                para(&["1. Soal"]),
                para(&["A. satu", "B. dua", "C. tiga", "D."]),
                para(&["Kunci: c.", "Poin: 2"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(shift_enter.sheet.errors, []);
        assert_eq!(shift_enter.sheet.questions[0].points, 2.0);
        assert_eq!(
            shift_enter.sheet.questions[0].question_type,
            QuestionType::MultipleChoice
        );
        Ok(())
    }

    #[test]
    fn reports_cut_questions_and_bad_choice_order() -> TestResult {
        let cut = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN PG"]),
                para(&["1. Perhatikan pernyataan berikut"]),
                para(&["1) Air mendidih"]),
                para(&["A. a"]),
                para(&["B. b"]),
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert!(
            cut.sheet.errors[0]
                .reason
                .contains("tulis pernyataan sebagai (1), (2)")
        );

        let bad_order = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN PG"]),
                para(&["1. Soal"]),
                para(&["A. 4"]),
                para(&["B."]),
                para(&["C. 6"]),
                para(&["Kunci: C"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            bad_order.sheet.errors[0].reason,
            "Bagian PG, soal 1: Pilihan harus berurutan A, B, C dan seterusnya, pilihan B kosong atau tidak berurutan"
        );
        Ok(())
    }

    #[test]
    fn reports_multi_key_pg_and_table_inside_vertical_question() -> TestResult {
        let multi_key_pg = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN PG"]),
                para(&["1. Soal"]),
                para(&["A. a"]),
                para(&["B. b"]),
                para(&["Kunci: A, B"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            multi_key_pg.sheet.errors[0].reason,
            "Bagian PG, soal 1: PG hanya boleh satu Kunci; gunakan BAGIAN PG KOMPLEKS untuk lebih dari satu jawaban"
        );

        let tbl_in_q = parse_word_sheet_direct(&build_docx(
            &[
                "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Versi Template</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>2</w:t></w:r></w:p></w:tc></w:tr></w:tbl>".to_owned(),
                para(&["BAGIAN ISIAN"]),
                para(&["1. Perhatikan tabel"]),
                "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Nilai</w:t></w:r></w:p></w:tc></w:tr></w:tbl>".to_owned(),
                para(&["Kunci: 9"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            tbl_in_q.sheet.errors,
            vec![ImportRowIssue {
                row: 0,
                reason: TABLE_IN_QUESTION.to_owned(),
            }]
        );
        Ok(())
    }

    #[test]
    fn reports_unknown_section_and_orphan_kunci() -> TestResult {
        let orphan = parse_word_sheet_direct(&build_docx(
            &[
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
                para(&["BAGIAN PG"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            orphan.sheet.errors,
            vec![ImportRowIssue {
                row: 0,
                reason: "Bagian tidak ditemukan sebelum soal".to_owned(),
            }]
        );

        let unknown = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN ISIAN"]),
                para(&["1. Tuliskan"]),
                para(&["Kunci: kitab"]),
                para(&["Poin: 1"]),
                para(&["BAGIAN ESAI"]),
                para(&["1. Jelaskan"]),
                para(&["Kunci: x"]),
                para(&["Poin: 5"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(unknown.sheet.questions.len(), 1);
        assert_eq!(
            unknown.sheet.errors[0].reason,
            "Bagian tidak dikenal: BAGIAN ESAI"
        );
        assert_eq!(
            unknown.sheet.errors[1].reason,
            "Bagian tidak ditemukan sebelum soal"
        );
        Ok(())
    }

    #[test]
    fn reports_stray_text_after_choices() -> TestResult {
        let stray = parse_word_sheet_direct(&build_docx(
            &[
                para(&["BAGIAN PG"]),
                para(&["1. Soal"]),
                para(&["A. satu"]),
                para(&["B. dua"]),
                para(&["catatan nyasar"]),
                para(&["Kunci: A"]),
                para(&["Poin: 1"]),
            ]
            .concat(),
        )?)?;
        assert_eq!(
            stray.sheet.errors,
            vec![ImportRowIssue {
                row: 1,
                reason: "Bagian PG, soal 1: teks tidak dikenali setelah pilihan".to_owned(),
            }]
        );
        Ok(())
    }
}
