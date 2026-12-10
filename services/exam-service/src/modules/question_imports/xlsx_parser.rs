use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx};

use crate::error::ExamError;
use crate::modules::question_imports::domain::inline_latex::text_to_html;
use crate::modules::question_imports::domain::validate::identity_from_map;
use crate::modules::question_imports::domain::{
    IMPORT_MAX_QUESTIONS, ImportRowIssue, ImportSheet, ParsedQuestion, SheetIdentity,
    build_import_content, parse_jenis, parse_points,
};
use crate::modules::question_imports::xlsx_guard::UNREADABLE_XLSX;
use crate::modules::questions::{Choice, ChoiceKey};

type SparseSheet = BTreeMap<u32, HashMap<u32, String>>;

fn format_float(value: f64) -> String {
    if !value.is_finite() {
        String::new()
    } else if value == 0.0 {
        "0".to_owned()
    } else if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

fn data_ref_to_string(cell: &DataRef<'_>) -> String {
    match cell {
        DataRef::SharedString(s) => (*s).to_owned(),
        DataRef::String(s) | DataRef::DateTimeIso(s) | DataRef::DurationIso(s) => s.clone(),
        DataRef::Int(i) => i.to_string(),
        DataRef::Float(f) => format_float(*f),
        DataRef::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
        DataRef::DateTime(dt) => dt.as_datetime().map_or_else(String::new, |d| d.to_string()),
        DataRef::Error(_) | DataRef::Empty => String::new(),
    }
}

fn read_sparse_sheet(
    book: &mut Xlsx<Cursor<&[u8]>>,
    sheet_name: &str,
) -> Result<SparseSheet, ExamError> {
    let merges = book
        .merge_cells_by_sheet_name(sheet_name)
        .unwrap_or_default();
    let mut reader = book
        .worksheet_cells_reader(sheet_name)
        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let mut rows: SparseSheet = BTreeMap::new();
    while let Some(cell) = reader
        .next_cell()
        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?
    {
        let text = data_ref_to_string(cell.get_value());
        if !text.is_empty() {
            let (r, c) = cell.get_position();
            rows.entry(r).or_default().insert(c, text);
        }
    }
    for dim in merges {
        let master = rows
            .get(&dim.start.0)
            .and_then(|r| r.get(&dim.start.1))
            .cloned();
        let Some(val) = master else {
            continue;
        };
        for r in dim.start.0..=dim.end.0 {
            for c in dim.start.1..=dim.end.1 {
                if (r, c) != dim.start {
                    rows.entry(r)
                        .or_default()
                        .entry(c)
                        .or_insert_with(|| val.clone());
                }
            }
        }
    }
    Ok(rows)
}

fn read_identity(book: &mut Xlsx<Cursor<&[u8]>>) -> Result<SheetIdentity, ExamError> {
    if !book.sheet_names().iter().any(|n| n == "Identitas") {
        return Ok(SheetIdentity::default());
    }
    let rows = read_sparse_sheet(book, "Identitas")?;
    let mut values: HashMap<String, String> = HashMap::new();
    for cols in rows.values() {
        let key = cols
            .get(&0)
            .map_or_else(String::new, |s| s.trim().to_lowercase());
        let val = cols
            .get(&1)
            .map_or_else(String::new, |s| s.trim().to_owned());
        values.insert(key, val);
    }
    Ok(identity_from_map(values))
}

fn cell_text<'a>(
    cols: &'a HashMap<u32, String>,
    headers: &HashMap<String, u32>,
    name: &str,
) -> &'a str {
    headers
        .get(name)
        .and_then(|c| cols.get(c))
        .map_or("", |s| s.trim())
}

fn parse_question_row(
    row_num: usize,
    cols: &HashMap<u32, String>,
    headers: &HashMap<String, u32>,
) -> Result<Option<ParsedQuestion>, String> {
    let type_name = cell_text(cols, headers, "jenis");
    let body = cell_text(cols, headers, "soal");
    if type_name.is_empty() && body.is_empty() {
        return Ok(None);
    }
    let q_type = parse_jenis(type_name).ok_or_else(|| "Jenis soal tidak dikenal".to_owned())?;
    let mut choices = Vec::new();
    for (key, col_name) in [
        (ChoiceKey::A, "a"),
        (ChoiceKey::B, "b"),
        (ChoiceKey::C, "c"),
        (ChoiceKey::D, "d"),
        (ChoiceKey::E, "e"),
    ] {
        let val = cell_text(cols, headers, col_name);
        if !val.is_empty() {
            choices.push(Choice {
                key,
                html: text_to_html(val),
            });
        }
    }
    let ignore_harakat = cell_text(cols, headers, "abaikan harakat").eq_ignore_ascii_case("ya");
    let content = build_import_content(
        q_type,
        &choices,
        cell_text(cols, headers, "kunci"),
        ignore_harakat,
    )?;
    let points = parse_points(cell_text(cols, headers, "poin"))?;
    Ok(Some(ParsedQuestion {
        row: row_num,
        question_type: q_type,
        body_html: text_to_html(body),
        content,
        points,
    }))
}

pub fn parse_excel_sheet(bytes: &[u8]) -> Result<ImportSheet, ExamError> {
    let mut book: Xlsx<_> =
        Xlsx::new(Cursor::new(bytes)).map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let mut result = ImportSheet {
        identity: read_identity(&mut book)?,
        questions: Vec::new(),
        errors: Vec::new(),
        warnings: Vec::new(),
    };
    if !book.sheet_names().iter().any(|n| n == "Soal") {
        result.errors.push(ImportRowIssue {
            row: 0,
            reason: "Lembar Soal tidak ditemukan".to_owned(),
        });
        return Ok(result);
    }
    let rows = read_sparse_sheet(&mut book, "Soal")?;
    let mut headers = HashMap::new();
    if let Some(header_row) = rows.get(&0) {
        for (&col, text) in header_row {
            headers.insert(text.trim().to_lowercase(), col);
        }
    }
    if !headers.contains_key("jenis") || !headers.contains_key("soal") {
        return Err(ExamError::bad_request(
            "Kolom Jenis dan Soal tidak ditemukan",
        ));
    }
    let mut counted = 0_usize;
    for (&row_idx, cols) in rows.range(1..) {
        let row_num = usize::try_from(row_idx).unwrap_or(0) + 1;
        match parse_question_row(row_num, cols, &headers) {
            Ok(None) => continue,
            Ok(Some(question)) => {
                counted += 1;
                result.questions.push(question);
            }
            Err(reason) => {
                counted += 1;
                result.errors.push(ImportRowIssue {
                    row: row_num,
                    reason,
                });
            }
        }
        if counted > IMPORT_MAX_QUESTIONS {
            return Err(ExamError::bad_request("Maksimal 500 soal per berkas"));
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use rust_xlsxwriter::{Format, Workbook};
    use serde_json::json;

    use super::*;
    use crate::modules::question_imports::domain::ImportRowIssue;
    use crate::modules::questions::QuestionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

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

    fn write_identity(wb: &mut Workbook, rows: &[(&str, &str)]) -> TestResult {
        let ws = wb.add_worksheet();
        ws.set_name("Identitas")?;
        for (r, (k, v)) in rows.iter().enumerate() {
            let row = u32::try_from(r)?;
            ws.write_string(row, 0, *k)?;
            if let Ok(num) = v.parse::<f64>()
                && v.chars().all(|c| c.is_ascii_digit())
            {
                ws.write_number(row, 1, num)?;
            } else {
                ws.write_string(row, 1, *v)?;
            }
        }
        Ok(())
    }

    fn build_wb(
        identity: Option<&[(&str, &str)]>,
        headers: &[&str],
        rows: &[&[Option<&str>]],
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut wb = Workbook::new();
        if let Some(id_rows) = identity {
            write_identity(&mut wb, id_rows)?;
        }
        let ws = wb.add_worksheet();
        ws.set_name("Soal")?;
        for (c, h) in headers.iter().enumerate() {
            ws.write_string(0, u16::try_from(c)?, *h)?;
        }
        for (r, row) in rows.iter().enumerate() {
            let row_idx = u32::try_from(r + 1)?;
            for (c, val) in row.iter().enumerate() {
                if let Some(text) = val {
                    ws.write_string(row_idx, u16::try_from(c)?, *text)?;
                }
            }
        }
        Ok(wb.save_to_buffer()?)
    }

    const DEFAULT_ID: [(&str, &str); 5] = [
        ("Versi Template", "2"),
        ("Nama Guru", "Budi"),
        ("NIK", "3204000000000001"),
        ("Mapel", "Matematika"),
        ("Tingkat", "8"),
    ];

    const PG_ROW: [Option<&str>; 11] = [
        Some("1"),
        Some("PG"),
        Some("Berapa $2+3$?"),
        Some("4"),
        Some("5"),
        Some("6"),
        None,
        None,
        Some("B"),
        None,
        Some("2"),
    ];

    #[test]
    fn reads_identity_and_reordered_headers() -> TestResult {
        let bytes = build_wb(Some(&DEFAULT_ID), &HEADERS, &[&PG_ROW])?;
        let sheet = parse_excel_sheet(&bytes)?;
        assert_eq!(sheet.identity.version, Some(2));
        assert_eq!(sheet.identity.teacher_name, "Budi");
        assert_eq!(sheet.identity.nik, "3204000000000001");
        assert_eq!(sheet.identity.subject_name, "Matematika");
        assert_eq!(sheet.identity.grade_level, Some(8));
        assert_eq!(sheet.errors, []);
        assert_eq!(sheet.questions.len(), 1);
        assert_eq!(sheet.questions[0].row, 2);
        assert_eq!(
            sheet.questions[0].question_type,
            QuestionType::MultipleChoice
        );
        assert_eq!(sheet.questions[0].points, 2.0);

        let reordered = build_wb(
            Some(&[
                ("versi template", "2"),
                ("TINGKAT", "VII"),
                ("mapel", "IPA"),
            ]),
            &["Poin", "Kunci", "Soal", "Jenis", "A", "B"],
            &[&[
                Some("2"),
                Some("B"),
                Some("Berapa $2+3$?"),
                Some("PG"),
                Some("4"),
                Some("5"),
            ]],
        )?;
        let r_sheet = parse_excel_sheet(&reordered)?;
        assert_eq!(r_sheet.identity.grade_level, Some(7));
        assert_eq!(r_sheet.questions.len(), 1);
        Ok(())
    }

    #[test]
    fn preserves_arabic_harakat_and_skips_blank_rows() -> TestResult {
        let arabic = "مَا مَعْنَى كِتَابٌ؟";
        let ar_bytes = build_wb(
            Some(&DEFAULT_ID),
            &HEADERS,
            &[
                &[None; 11],
                &[
                    Some("1"),
                    Some("Isian"),
                    Some(arabic),
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some("كِتَابٌ"),
                    Some("Ya"),
                    None,
                ],
            ],
        )?;
        let ar_sheet = parse_excel_sheet(&ar_bytes)?;
        assert_eq!(ar_sheet.questions.len(), 1);
        assert_eq!(ar_sheet.questions[0].row, 3);
        assert_eq!(
            ar_sheet.questions[0].body_html,
            format!("<p dir=\"auto\">{arabic}</p>")
        );
        assert_eq!(
            ar_sheet.questions[0].content,
            json!({
                "answer": {
                    "accepted": ["كِتَابٌ"],
                    "ignoreCase": true,
                    "ignoreHarakat": true
                }
            })
        );
        Ok(())
    }

    #[test]
    fn reports_missing_sheets_headers_and_unknown_jenis() -> TestResult {
        let mut no_soal = Workbook::new();
        write_identity(&mut no_soal, &[("Versi Template", "2")])?;
        let s = parse_excel_sheet(&no_soal.save_to_buffer()?)?;
        assert_eq!(
            s.errors,
            vec![ImportRowIssue {
                row: 0,
                reason: "Lembar Soal tidak ditemukan".to_owned(),
            }]
        );

        let no_id = build_wb(None, &HEADERS, &[&PG_ROW])?;
        assert_eq!(parse_excel_sheet(&no_id)?.identity.version, None);

        let bad_jenis = build_wb(
            Some(&DEFAULT_ID),
            &HEADERS,
            &[&[
                Some("1"),
                Some("Pilgan"),
                Some("Q"),
                Some("a"),
                Some("b"),
                None,
                None,
                None,
                Some("A"),
                None,
                None,
            ]],
        )?;
        assert_eq!(
            parse_excel_sheet(&bad_jenis)?.errors,
            vec![ImportRowIssue {
                row: 2,
                reason: "Jenis soal tidak dikenal".to_owned(),
            }]
        );
        Ok(())
    }

    #[test]
    fn rejects_missing_required_headers_corrupt_file_and_over_500_rows() -> TestResult {
        let bad_headers = build_wb(Some(&DEFAULT_ID), &["No", "Pertanyaan"], &[])?;
        assert_eq!(
            parse_excel_sheet(&bad_headers).err().map(|e| e.to_string()),
            Some("Kolom Jenis dan Soal tidak ditemukan".to_owned())
        );
        assert_eq!(
            parse_excel_sheet(b"bukan xlsx")
                .err()
                .map(|e| e.to_string()),
            Some("Berkas Excel tidak bisa dibaca".to_owned())
        );
        let many_rows: Vec<&[Option<&str>]> = (0..501).map(|_| PG_ROW.as_slice()).collect();
        let over = build_wb(Some(&DEFAULT_ID), &HEADERS, &many_rows)?;
        assert_eq!(
            parse_excel_sheet(&over).err().map(|e| e.to_string()),
            Some("Maksimal 500 soal per berkas".to_owned())
        );
        Ok(())
    }

    #[test]
    fn handles_sparse_high_row() -> TestResult {
        let mut wb = Workbook::new();
        write_identity(&mut wb, &DEFAULT_ID)?;
        let ws = wb.add_worksheet();
        ws.set_name("Soal")?;
        for (c, h) in HEADERS.iter().enumerate() {
            ws.write_string(0, u16::try_from(c)?, *h)?;
        }
        ws.write_string(199_999, 1, "PG")?;
        ws.write_string(199_999, 2, "Soal jauh")?;
        ws.write_string(199_999, 3, "a")?;
        ws.write_string(199_999, 4, "b")?;
        ws.write_string(199_999, 8, "A")?;
        let sparse = parse_excel_sheet(&wb.save_to_buffer()?)?;
        assert_eq!(sparse.questions.len(), 1);
        assert_eq!(sparse.questions[0].row, 200_000);
        Ok(())
    }

    #[test]
    fn propagates_merged_cells_and_handles_empty_merges() -> TestResult {
        let mut merged_wb = Workbook::new();
        write_identity(&mut merged_wb, &DEFAULT_ID)?;
        let mws = merged_wb.add_worksheet();
        mws.set_name("Soal")?;
        let fmt = Format::new();
        for (c, h) in HEADERS.iter().enumerate() {
            mws.write_string(0, u16::try_from(c)?, *h)?;
        }
        mws.merge_range(0, 11, 0, 12, "", &fmt)?;
        mws.merge_range(1, 1, 2, 1, "PG", &fmt)?;
        mws.write_string(1, 2, "Soal 1")?;
        mws.write_string(1, 3, "a")?;
        mws.write_string(1, 4, "b")?;
        mws.write_string(1, 8, "A")?;
        mws.write_string(2, 2, "Soal 2")?;
        mws.write_string(2, 3, "c")?;
        mws.write_string(2, 4, "d")?;
        mws.write_string(2, 8, "B")?;
        mws.merge_range(3, 1, 4, 1, "", &fmt)?;
        mws.write_string(3, 2, "Soal 3")?;
        mws.write_string(4, 2, "Soal 4")?;
        let parsed = parse_excel_sheet(&merged_wb.save_to_buffer()?)?;
        assert_eq!(parsed.questions.len(), 2);
        assert_eq!(
            parsed.errors,
            vec![
                ImportRowIssue {
                    row: 4,
                    reason: "Jenis soal tidak dikenal".to_owned(),
                },
                ImportRowIssue {
                    row: 5,
                    reason: "Jenis soal tidak dikenal".to_owned(),
                },
            ]
        );
        Ok(())
    }
}
