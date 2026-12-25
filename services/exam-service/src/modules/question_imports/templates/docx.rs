use std::io::{Cursor, Write};

use platform_core::error::AppError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::modules::question_imports::domain::TypeCounts;
use crate::modules::question_imports::templates::{
    QUESTION_HEADERS, TEMPLATE_IDENTITY, TEMPLATE_NOTES, TEMPLATE_QUESTIONS,
};
use crate::modules::questions::QuestionType;

const XML_HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const CONTENT_TYPES: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
    r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
    r#"<Default Extension="xml" ContentType="application/xml"/>"#,
    r#"<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
    r#"</Types>"#
);
const RELS_XML: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>"#,
    r#"</Relationships>"#
);
const TABLE_PROPERTIES: &str = concat!(
    r#"<w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders>"#,
    r#"<w:top w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"<w:left w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"<w:bottom w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"<w:right w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"<w:insideH w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"<w:insideV w:val="single" w:sz="4" w:space="0" w:color="000000"/>"#,
    r#"</w:tblBorders></w:tblPr>"#
);

fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn paragraph(text: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
        escape_xml(text)
    )
}

fn cell(text: &str) -> String {
    format!(
        r#"<w:tc><w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:tc>"#,
        escape_xml(text)
    )
}

fn table(rows: &[Vec<String>]) -> String {
    let mut out = format!("<w:tbl>{TABLE_PROPERTIES}");
    for row in rows {
        out.push_str("<w:tr>");
        for val in row {
            out.push_str(&cell(val));
        }
        out.push_str("</w:tr>");
    }
    out.push_str("</w:tbl>");
    out
}

fn build_docx_package(body: &str) -> Result<Vec<u8>, AppError> {
    let document = format!(
        r#"{XML_HEADER}<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (name, content) in [
            ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
            ("_rels/.rels", RELS_XML.as_bytes()),
            ("word/document.xml", document.as_bytes()),
        ] {
            writer
                .start_file(name, opts)
                .map_err(|err| AppError::internal(format!("docx zip start: {err}")))?;
            writer
                .write_all(content)
                .map_err(|err| AppError::internal(format!("docx zip write: {err}")))?;
        }
        writer
            .finish()
            .map_err(|err| AppError::internal(format!("docx zip finish: {err}")))?;
    }
    Ok(cursor.into_inner())
}

pub(crate) fn build_docx_template() -> Result<Vec<u8>, AppError> {
    let id_rows: Vec<Vec<String>> = TEMPLATE_IDENTITY
        .iter()
        .map(|(k, v)| vec![(*k).to_owned(), (*v).to_owned()])
        .collect();
    let mut q_rows = Vec::with_capacity(1 + TEMPLATE_QUESTIONS.len());
    q_rows.push(QUESTION_HEADERS.iter().map(|h| (*h).to_owned()).collect());
    for q in &TEMPLATE_QUESTIONS {
        let mut row = vec![q.no.to_string(), q.kind.to_owned(), q.question.to_owned()];
        for choice in q.choices {
            row.push(choice.unwrap_or("").to_owned());
        }
        row.push(q.answer_key.to_owned());
        row.push(q.ignore_harakat.unwrap_or("").to_owned());
        row.push(format!("{}", q.points));
        q_rows.push(row);
    }
    let mut body = String::new();
    body.push_str(&paragraph("Isi tabel identitas di bawah, lalu tabel soal."));
    body.push_str(&table(&id_rows));
    body.push_str(&paragraph(
        "Tabel soal: satu baris satu soal. Jangan ubah judul kolom.",
    ));
    body.push_str(&table(&q_rows));
    for note in TEMPLATE_NOTES {
        body.push_str(&paragraph(note));
    }
    build_docx_package(&body)
}

fn vertical_section_meta(q_type: QuestionType) -> (&'static str, &'static [&'static str]) {
    match q_type {
        QuestionType::MultipleChoice => ("BAGIAN PG", &["A", "B", "C", "D"]),
        QuestionType::MultipleResponse => ("BAGIAN PG KOMPLEKS", &["A", "B", "C", "D", "E"]),
        QuestionType::TrueFalse => ("BAGIAN BENAR/SALAH", &[]),
        QuestionType::ShortAnswer => ("BAGIAN ISIAN", &[]),
        QuestionType::Essay => ("BAGIAN URAIAN", &[]),
    }
}

pub(crate) fn build_vertical_docx_template(counts: TypeCounts) -> Result<Vec<u8>, AppError> {
    let id_rows = vec![
        vec!["Versi Template".to_owned(), "2".to_owned()],
        vec!["Nama Guru".to_owned(), String::new()],
        vec!["NIK".to_owned(), String::new()],
        vec!["Mapel".to_owned(), String::new()],
        vec!["Tingkat".to_owned(), String::new()],
    ];
    let mut body = String::new();
    body.push_str(&paragraph(
        "Isi identitas di atas. Tulis soal di tiap bagian, lalu Kunci dan Poin.",
    ));
    body.push_str(&table(&id_rows));
    let mut number = 0_usize;
    let order = [
        QuestionType::MultipleChoice,
        QuestionType::MultipleResponse,
        QuestionType::TrueFalse,
        QuestionType::ShortAnswer,
        QuestionType::Essay,
    ];
    for q_type in order {
        let count = counts.get(q_type);
        if count == 0 {
            continue;
        }
        let (label, letters) = vertical_section_meta(q_type);
        body.push_str(&paragraph(label));
        for _ in 0..count {
            number += 1;
            body.push_str(&paragraph(&format!("{number}. <tulis soal di sini>")));
            for letter in letters {
                body.push_str(&paragraph(&format!("{letter}.")));
            }
            body.push_str(&paragraph("Kunci:"));
            body.push_str(&paragraph("Poin:"));
        }
    }
    build_docx_package(&body)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read, Write};

    use regex::Regex;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;
    use crate::modules::question_imports::docx_table::parse_word_sheet_safe;
    use crate::modules::questions::QuestionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn doc_xml(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        let mut out = String::new();
        archive
            .by_name("word/document.xml")?
            .read_to_string(&mut out)?;
        Ok(out)
    }

    fn replace_doc_xml(bytes: &[u8], xml: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for idx in 0..archive.len() {
                let mut file = archive.by_index(idx)?;
                let name = file.name()?.into_owned();
                writer.start_file(&name, opts)?;
                if name == "word/document.xml" {
                    writer.write_all(xml.as_bytes())?;
                } else {
                    let mut buf = Vec::new();
                    file.read_to_end(&mut buf)?;
                    writer.write_all(&buf)?;
                }
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    }

    #[test]
    fn table_docx_template_round_trips_without_errors() -> TestResult {
        let bytes = build_docx_template()?;
        let xml = doc_xml(&bytes)?;
        assert_eq!(xml.matches("<w:tbl>").count(), 2);
        assert!(xml.contains("<w:tblBorders>"));
        assert!(xml.contains("Versi Template"));

        let parsed = parse_word_sheet_safe(&bytes)?;
        assert_eq!(parsed.sheet.identity.version, Some(2));
        assert_eq!(parsed.sheet.errors, []);
        assert_eq!(
            parsed
                .sheet
                .questions
                .iter()
                .map(|q| q.question_type)
                .collect::<Vec<_>>(),
            vec![
                QuestionType::MultipleChoice,
                QuestionType::MultipleResponse,
                QuestionType::TrueFalse,
                QuestionType::ShortAnswer,
                QuestionType::Essay,
            ]
        );
        Ok(())
    }

    #[test]
    fn vertical_docx_template_generates_standard_slots_and_blank_errors() -> TestResult {
        let std_bytes = build_vertical_docx_template(TypeCounts::STANDARD)?;
        let xml = doc_xml(&std_bytes)?;
        assert!(xml.contains("BAGIAN PG"));
        assert!(xml.contains("BAGIAN PG KOMPLEKS"));
        assert!(xml.contains("BAGIAN BENAR/SALAH"));
        assert!(xml.contains("BAGIAN URAIAN"));
        assert!(!xml.contains("BAGIAN ISIAN"));
        assert_eq!(xml.matches("tulis soal di sini").count(), 45);
        assert_eq!(xml.matches("<w:tbl>").count(), 1);

        let blank = parse_word_sheet_safe(&std_bytes)?;
        assert_eq!(blank.sheet.identity.version, Some(2));
        assert_eq!(blank.sheet.questions.len(), 0);
        assert_eq!(blank.sheet.errors.len(), 45);
        assert!(
            blank
                .sheet
                .errors
                .iter()
                .all(|e| e.refusal.code == "SECTION_QUESTION_INVALID")
        );
        Ok(())
    }

    #[test]
    fn vertical_docx_template_round_trips_filled_copy() -> TestResult {
        let one_each = TypeCounts {
            multiple_choice: 1,
            multiple_response: 1,
            true_false: 1,
            short_answer: 1,
            essay: 1,
        };
        let tpl = build_vertical_docx_template(one_each)?;
        let raw_xml = doc_xml(&tpl)?;
        let mut bodies = vec![
            "Berapa 2+3?",
            "Pilih bilangan genap.",
            "Bumi berbentuk bulat.",
            "Ibu kota Indonesia?",
            "Jelaskan gotong royong.",
        ]
        .into_iter();
        let mut choices = vec!["4", "5", "6", "7", "2", "3", "4", "5", "6"].into_iter();
        let mut keys = vec!["B", "A, C", "Benar", "Jakarta|DKI Jakarta", "Kerja sama"].into_iter();
        let mut points = vec!["1", "2", "1", "1", "5"].into_iter();
        let tag_re = Regex::new(r#"<w:t xml:space="preserve">([^<]*)</w:t>"#)?;
        let choice_re = Regex::new(r"^[A-E]\.$")?;
        let filled_xml = tag_re.replace_all(&raw_xml, |caps: &regex::Captures<'_>| {
            let text = &caps[1];
            let next = if text.contains("&lt;tulis soal di sini&gt;") {
                text.replace("&lt;tulis soal di sini&gt;", bodies.next().unwrap_or(""))
            } else if choice_re.is_match(text) {
                format!("{text} {}", choices.next().unwrap_or(""))
            } else if text == "Kunci:" {
                format!("Kunci: {}", keys.next().unwrap_or(""))
            } else if text == "Poin:" {
                format!("Poin: {}", points.next().unwrap_or(""))
            } else {
                text.to_owned()
            };
            format!("<w:t xml:space=\"preserve\">{next}</w:t>")
        });

        let parsed = parse_word_sheet_safe(&replace_doc_xml(&tpl, &filled_xml)?)?;
        assert_eq!(parsed.sheet.errors, []);
        assert_eq!(
            parsed
                .sheet
                .questions
                .iter()
                .map(|q| q.points)
                .collect::<Vec<_>>(),
            vec![1.0, 2.0, 1.0, 1.0, 5.0]
        );
        Ok(())
    }
}
