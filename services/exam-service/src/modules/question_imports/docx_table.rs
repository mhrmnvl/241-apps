use std::collections::HashMap;

use platform_core::error::{AppError, Refusal};

use crate::modules::question_imports::docx_reader::{
    DocxDocument, ExtractedImage, is_docx_kept_entry, read_docx_parts,
};
use crate::modules::question_imports::docx_vertical::{
    has_vertical_sections, read_vertical_questions,
};
use crate::modules::question_imports::domain::inline_latex::inline_to_html;
use crate::modules::question_imports::domain::validate::{identity_from_map, is_blank, plain};
use crate::modules::question_imports::domain::{
    IMPORT_MAX_QUESTIONS, ImportRowIssue, ImportSheet, ParsedQuestion, SheetIdentity,
    build_import_content, parse_points, parse_question_type,
};
use crate::modules::questions::{Choice, ChoiceKey};
use crate::shared::archive_guard::{DEFAULT_XML_BUDGET, inflate_archive};

#[derive(Debug, Clone)]
pub(super) struct ParsedWordDocument {
    pub sheet: ImportSheet,
    pub images: Vec<ExtractedImage>,
}

fn read_identity(rows: &[Vec<String>]) -> SheetIdentity {
    let mut values: HashMap<String, String> = HashMap::new();
    for row in rows {
        let label = row.first().map_or("", String::as_str);
        let value = row.get(1).map_or("", String::as_str);
        values.insert(plain(label).to_lowercase(), plain(value));
    }
    identity_from_map(values)
}

fn read_columns(header: &[String]) -> HashMap<String, usize> {
    let mut cols = HashMap::new();
    for (idx, cell) in header.iter().enumerate() {
        cols.insert(plain(cell).to_lowercase(), idx);
    }
    cols
}

fn cell_of<'a>(cells: &'a [String], columns: &HashMap<String, usize>, name: &str) -> &'a str {
    columns
        .get(name)
        .and_then(|&idx| cells.get(idx))
        .map_or("", String::as_str)
}

fn parse_table_row(
    row: usize,
    cells: &[String],
    columns: &HashMap<String, usize>,
) -> Result<Option<ParsedQuestion>, Refusal> {
    let type_name = plain(cell_of(cells, columns, "jenis"));
    let body = cell_of(cells, columns, "soal");
    if type_name.is_empty() && plain(body).is_empty() {
        return Ok(None);
    }
    let q_type =
        parse_question_type(&type_name).ok_or_else(|| Refusal::new("UNKNOWN_QUESTION_TYPE"))?;
    let mut choices = Vec::new();
    for (key, col_name) in [
        (ChoiceKey::A, "a"),
        (ChoiceKey::B, "b"),
        (ChoiceKey::C, "c"),
        (ChoiceKey::D, "d"),
        (ChoiceKey::E, "e"),
    ] {
        let html = cell_of(cells, columns, col_name);
        if !is_blank(html) {
            choices.push(Choice {
                key,
                html: inline_to_html(html),
            });
        }
    }
    let ignore_harakat =
        plain(cell_of(cells, columns, "abaikan harakat")).eq_ignore_ascii_case("ya");
    let content = build_import_content(
        q_type,
        &choices,
        &plain(cell_of(cells, columns, "kunci")),
        ignore_harakat,
    )?;
    let points = parse_points(&plain(cell_of(cells, columns, "poin")))?;
    Ok(Some(ParsedQuestion {
        row,
        question_type: q_type,
        body_html: inline_to_html(body),
        content,
        points,
    }))
}

fn build_vertical_sheet(
    doc: DocxDocument,
    identity: SheetIdentity,
) -> Result<ParsedWordDocument, AppError> {
    let vertical = read_vertical_questions(&doc.blocks);
    let counted = vertical.questions.len() + vertical.errors.iter().filter(|e| e.row > 0).count();
    if counted > IMPORT_MAX_QUESTIONS {
        return Err(AppError::bad_request("TOO_MANY_QUESTIONS_IN_FILE").with("max", 500));
    }
    let mut errors: Vec<ImportRowIssue> = doc
        .tables
        .iter()
        .skip(1)
        .map(|_| ImportRowIssue {
            row: 0,
            refusal: Refusal::new("TABLE_IN_QUESTION"),
        })
        .collect();
    errors.extend(vertical.errors);
    Ok(ParsedWordDocument {
        sheet: ImportSheet {
            identity,
            questions: vertical.questions,
            errors,
            warnings: Vec::new(),
        },
        images: doc.images,
    })
}

fn collect_table_rows(
    data: &[Vec<String>],
    columns: &HashMap<String, usize>,
    sheet: &mut ImportSheet,
) -> Result<(), AppError> {
    let mut counted = 0_usize;
    for (idx, cells) in data.iter().enumerate() {
        let row = idx + 2;
        match parse_table_row(row, cells, columns) {
            Ok(None) => continue,
            Ok(Some(question)) => {
                counted += 1;
                sheet.questions.push(question);
            }
            Err(refusal) => {
                counted += 1;
                sheet.errors.push(ImportRowIssue { row, refusal });
            }
        }
        if counted > IMPORT_MAX_QUESTIONS {
            return Err(AppError::bad_request("TOO_MANY_QUESTIONS_IN_FILE").with("max", 500));
        }
    }
    Ok(())
}

fn build_table_sheet(
    doc: DocxDocument,
    identity: SheetIdentity,
) -> Result<ParsedWordDocument, AppError> {
    let mut sheet = ImportSheet {
        identity,
        questions: Vec::new(),
        errors: Vec::new(),
        warnings: doc
            .tables
            .iter()
            .skip(2)
            .map(|_| Refusal::new("EXTRA_TABLE_IGNORED"))
            .collect(),
    };
    let Some(question_rows) = doc.tables.get(1) else {
        sheet.errors.push(ImportRowIssue {
            row: 0,
            refusal: Refusal::new("QUESTION_TABLE_NOT_FOUND"),
        });
        return Ok(ParsedWordDocument {
            sheet,
            images: doc.images,
        });
    };
    let Some((header, data)) = question_rows.split_first() else {
        return Err(AppError::bad_request("QUESTION_COLUMNS_MISSING"));
    };
    let columns = read_columns(header);
    if !columns.contains_key("jenis") || !columns.contains_key("soal") {
        return Err(AppError::bad_request("QUESTION_COLUMNS_MISSING"));
    }
    collect_table_rows(data, &columns, &mut sheet)?;
    Ok(ParsedWordDocument {
        sheet,
        images: doc.images,
    })
}

fn build_sheet_from_doc(doc: DocxDocument) -> Result<ParsedWordDocument, AppError> {
    let identity = doc
        .tables
        .first()
        .map_or_else(SheetIdentity::default, |rows| read_identity(rows));
    if has_vertical_sections(&doc.blocks) {
        build_vertical_sheet(doc, identity)
    } else {
        build_table_sheet(doc, identity)
    }
}

pub(super) fn parse_word_sheet_safe(bytes: &[u8]) -> Result<ParsedWordDocument, AppError> {
    let parts = inflate_archive(bytes, &DEFAULT_XML_BUDGET, is_docx_kept_entry, None)?;
    let doc = read_docx_parts(&parts)?;
    build_sheet_from_doc(doc)
}

#[cfg(test)]
pub(crate) fn parse_word_sheet_direct(bytes: &[u8]) -> Result<ParsedWordDocument, AppError> {
    use crate::modules::question_imports::docx_reader::UNREADABLE_DOCX;
    use crate::shared::archive_guard::INVALID_ARCHIVE;

    let parts =
        inflate_archive(bytes, &DEFAULT_XML_BUDGET, is_docx_kept_entry, None).map_err(|err| {
            match err {
                AppError::BadRequest(refusal) if refusal.code == INVALID_ARCHIVE => {
                    AppError::bad_request(UNREADABLE_DOCX)
                }
                other => other,
            }
        })?;
    let doc = read_docx_parts(&parts)?;
    build_sheet_from_doc(doc)
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use serde_json::json;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    use super::*;
    use crate::modules::question_imports::domain::ImportRowIssue;
    use crate::modules::questions::QuestionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const XML_HDR: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    const PNG: [u8; 67] = [
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    fn cell(text: &str) -> String {
        format!(r#"<w:tc><w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p></w:tc>"#)
    }

    fn table(rows: &[&[&str]]) -> String {
        use std::fmt::Write as _;

        let mut out = String::from("<w:tbl>");
        for r in rows {
            out.push_str("<w:tr>");
            for c in *r {
                let _ = write!(out, "{}", cell(c));
            }
            out.push_str("</w:tr>");
        }
        out.push_str("</w:tbl>");
        out
    }

    const IMAGE_CELL: &str = concat!(
        "<w:tc><w:p><w:r><w:drawing><wp:inline><a:graphic>",
        "<a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">",
        "<pic:pic><pic:blipFill><a:blip r:embed=\"rId1\"/></pic:blipFill></pic:pic>",
        "</a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p></w:tc>"
    );

    fn build_docx_with_image(body: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            w.start_file("[Content_Types].xml", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#
                )
                .as_bytes(),
            )?;
            w.start_file("_rels/.rels", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#
                )
                .as_bytes(),
            )?;
            w.start_file("word/_rels/document.xml.rels", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/></Relationships>"#
                )
                .as_bytes(),
            )?;
            w.start_file("word/media/image1.png", opts)?;
            w.write_all(&PNG)?;
            w.start_file("word/document.xml", opts)?;
            w.write_all(
                format!(
                    r#"{XML_HDR}<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>{body}</w:body></w:document>"#
                )
                .as_bytes(),
            )?;
            w.finish()?;
        }
        Ok(cursor.into_inner())
    }

    const HEADERS: [&str; 11] = [
        "No",
        "Jenis",
        "Soal",
        "A",
        "B",
        "C",
        "D",
        "E",
        "Kunci",
        "Abaikan harakat",
        "Poin",
    ];
    const IDENTITY: [&[&str]; 5] = [
        &["Versi Template", "2"],
        &["Nama Guru", "Budi"],
        &["NIK", "3204000000000001"],
        &["Mapel", "Matematika"],
        &["Tingkat", "VIII"],
    ];
    const PG_ROW: [&str; 11] = [
        "1",
        "PG",
        "Berapa $2+3$?",
        "4",
        "5",
        "6",
        "",
        "",
        "B",
        "",
        "2",
    ];

    #[test]
    fn parses_table_v2_identity_and_questions() -> TestResult {
        let bytes = build_docx_with_image(&format!(
            "{}{}",
            table(&IDENTITY),
            table(&[&HEADERS, &PG_ROW])
        ))?;
        let parsed = parse_word_sheet_direct(&bytes)?;
        assert_eq!(parsed.sheet.identity.version, Some(2));
        assert_eq!(parsed.sheet.identity.grade_level, Some(8));
        assert_eq!(parsed.sheet.errors, []);
        assert_eq!(parsed.sheet.warnings, []);
        assert_eq!(parsed.sheet.questions.len(), 1);
        assert_eq!(
            parsed.sheet.questions[0].body_html,
            "<p>Berapa <span data-latex=\"2+3\">2+3</span>?</p>"
        );
        assert_eq!(
            parsed.sheet.questions[0].content,
            json!({
                "choices": [
                    { "key": "A", "html": "<p>4</p>" },
                    { "key": "B", "html": "<p>5</p>" },
                    { "key": "C", "html": "<p>6</p>" },
                ],
                "answer": { "key": "B" }
            })
        );
        Ok(())
    }

    #[test]
    fn warns_on_extra_tables_and_extracts_table_images() -> TestResult {
        let extra_tbl = build_docx_with_image(&format!(
            "{}{}{}",
            table(&IDENTITY),
            table(&[&HEADERS, &PG_ROW]),
            table(&[&["catatan", "tidak dibaca"]])
        ))?;
        let extra = parse_word_sheet_direct(&extra_tbl)?;
        assert_eq!(extra.sheet.warnings, [Refusal::new("EXTRA_TABLE_IGNORED")]);

        let img_tbl = format!(
            "{}<w:tbl><w:tr>{}</w:tr><w:tr>{}{}{}</w:tr></w:tbl>",
            table(&IDENTITY),
            HEADERS.iter().map(|h| cell(h)).collect::<String>(),
            cell("1"),
            cell("Uraian"),
            IMAGE_CELL,
        );
        let with_img = parse_word_sheet_direct(&build_docx_with_image(&img_tbl)?)?;
        assert_eq!(with_img.images.len(), 1);
        let pid = with_img.images[0].placeholder_id.to_string();
        assert!(
            with_img.sheet.questions[0]
                .body_html
                .contains(&format!("data-file-id=\"{pid}\""))
        );
        assert_eq!(
            with_img.sheet.questions[0].question_type,
            QuestionType::Essay
        );
        Ok(())
    }

    #[test]
    fn reports_missing_table_unknown_type_limit_and_unreadable_docx() -> TestResult {
        let no_tbl = parse_word_sheet_direct(&build_docx_with_image(
            "<w:p><w:r><w:t>Tanpa tabel</w:t></w:r></w:p>",
        )?)?;
        assert_eq!(
            no_tbl.sheet.errors,
            vec![ImportRowIssue {
                row: 0,
                refusal: Refusal::new("QUESTION_TABLE_NOT_FOUND"),
            }]
        );

        let bad_type = parse_word_sheet_direct(&build_docx_with_image(&format!(
            "{}{}",
            table(&IDENTITY),
            table(&[
                &HEADERS,
                &["1", "Esai", "Soal", "", "", "", "", "", "", "", ""]
            ])
        ))?)?;
        assert_eq!(
            bad_type.sheet.errors,
            vec![ImportRowIssue {
                row: 2,
                refusal: Refusal::new("UNKNOWN_QUESTION_TYPE"),
            }]
        );

        let mut rows: Vec<&[&str]> = Vec::with_capacity(502);
        rows.push(&HEADERS);
        for _ in 0..501 {
            rows.push(&PG_ROW);
        }
        let over = build_docx_with_image(&format!("{}{}", table(&IDENTITY), table(&rows)))?;
        assert_eq!(
            parse_word_sheet_direct(&over)
                .err()
                .map(|e| e.into_refusal().code),
            Some("TOO_MANY_QUESTIONS_IN_FILE".to_owned())
        );

        assert_eq!(
            parse_word_sheet_direct(b"bukan docx")
                .err()
                .map(|e| e.into_refusal().code),
            Some("INVALID_WORD_FILE".to_owned())
        );
        Ok(())
    }
}
