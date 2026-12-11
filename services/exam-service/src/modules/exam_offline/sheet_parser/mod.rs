mod csv;
mod xlsx;
mod xlsx_guard;
mod xlsx_rels;
mod xlsx_xml;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::OFFLINE_IMPORT_MAX_ROWS;

const HEADER_SCAN: usize = 10;
const MAX_HEADER_COLS: usize = 30;
const ZIP_SIGNATURE: &[u8; 4] = &[0x50, 0x4b, 0x03, 0x04];

pub(super) const RAW_ROW_LIMIT: usize = 10_000;
pub(super) const TOO_MANY_ROWS: &str = "Maksimal 500 baris per berkas";
pub(super) const UNREADABLE_XLSX: &str = "Berkas Excel tidak bisa dibaca";

const MISMATCH_MSG: &str = "Isi berkas tidak sesuai dengan jenisnya";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreSheetRow {
    pub row: usize,
    pub participant_number: String,
    pub score: String,
    pub note: Option<String>,
}

pub(super) trait Table {
    fn row_count(&self) -> usize;
    fn cell(&self, row: usize, column: usize) -> String;
}

struct HeaderCols {
    row: usize,
    number: usize,
    score: usize,
    note: Option<usize>,
}

fn header_key(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn find_header(table: &dyn Table) -> Result<HeaderCols, ExamError> {
    let limit = HEADER_SCAN.min(table.row_count());
    for row in 1..=limit {
        let (mut number, mut score, mut note) = (None, None, None);
        for col in 1..=MAX_HEADER_COLS {
            let key = header_key(&table.cell(row, col));
            match key.as_str() {
                "nopeserta" if number.is_none() => number = Some(col),
                "score" | "nilai" if score.is_none() => score = Some(col),
                "note" | "catatan" if note.is_none() => note = Some(col),
                _ => {}
            }
        }
        if let (Some(n), Some(s)) = (number, score) {
            return Ok(HeaderCols {
                row,
                number: n,
                score: s,
                note,
            });
        }
    }
    Err(ExamError::bad_request(
        "Kolom No. Peserta dan Score tidak ditemukan",
    ))
}

fn extract_rows(table: &dyn Table) -> Result<Vec<ScoreSheetRow>, ExamError> {
    let header = find_header(table)?;
    let mut rows = Vec::new();
    for row in (header.row + 1)..=table.row_count() {
        let participant_number = table.cell(row, header.number);
        let score = table.cell(row, header.score);
        let note = header.note.map(|col| table.cell(row, col));
        if participant_number.is_empty()
            && score.is_empty()
            && note.as_deref().unwrap_or("").is_empty()
        {
            continue;
        }
        rows.push(ScoreSheetRow {
            row,
            participant_number,
            score,
            note,
        });
        if rows.len() > OFFLINE_IMPORT_MAX_ROWS {
            return Err(ExamError::bad_request(TOO_MANY_ROWS));
        }
    }
    Ok(rows)
}

pub fn is_xlsx_upload(original_name: &str) -> Result<bool, ExamError> {
    let ext = std::path::Path::new(original_name)
        .extension()
        .and_then(|e| e.to_str());
    if ext.is_some_and(|e| e.eq_ignore_ascii_case("xlsx")) {
        Ok(true)
    } else if ext.is_some_and(|e| e.eq_ignore_ascii_case("csv")) {
        Ok(false)
    } else {
        Err(ExamError::bad_request("Berkas harus .xlsx atau .csv"))
    }
}

pub fn parse_score_sheet(
    bytes: &[u8],
    original_name: &str,
) -> Result<Vec<ScoreSheetRow>, ExamError> {
    let expects_xlsx = is_xlsx_upload(original_name)?;
    let zipped = bytes.starts_with(ZIP_SIGNATURE);
    if zipped != expects_xlsx {
        return Err(ExamError::bad_request(MISMATCH_MSG));
    }
    if zipped {
        let table = xlsx::read_xlsx(bytes)?;
        extract_rows(&table)
    } else {
        let table = csv::read_csv(bytes)?;
        extract_rows(&table)
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;
    use std::io::{Cursor, Read, Write};

    use uuid::Uuid;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;
    use crate::modules::exam_activities::ExamOfflineKind;
    use crate::modules::exam_offline::domain::{OfflineRosterRow, OfflineStudentState};
    use crate::modules::exam_offline::sheet_builder::{
        ScoreSheetBuildInput, build_score_sheet_xlsx,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn zip_replace(
        bytes: &[u8],
        edit_part: &str,
        f: impl Fn(&str) -> String,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for i in 0..archive.len() {
                let mut file = archive.by_index(i)?;
                let name = file.name()?.into_owned();
                let mut data = Vec::new();
                file.read_to_end(&mut data)?;
                if name == edit_part {
                    let s = String::from_utf8(data)?;
                    data = f(&s).into_bytes();
                }
                writer.start_file(name, opts)?;
                writer.write_all(&data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    }

    #[test]
    fn parses_csv_with_semicolon_bom_quotes_and_rejects_control_chars_and_over_500_rows() {
        let csv = "\u{feff}No. Peserta;Nama;Score;Note\r\n7-001;\"Ani; A\";42,5;\"kata \"\"bagus\"\"\"\r\n";
        let rows = parse_score_sheet(csv.as_bytes(), "nilai.csv");
        assert_eq!(
            rows.ok(),
            Some(vec![ScoreSheetRow {
                row: 2,
                participant_number: "7-001".to_owned(),
                score: "42,5".to_owned(),
                note: Some("kata \"bagus\"".to_owned()),
            }])
        );

        let comma = "No. Peserta,Score\n7-001,40\n";
        assert_eq!(
            parse_score_sheet(comma.as_bytes(), "nilai.csv").ok(),
            Some(vec![ScoreSheetRow {
                row: 2,
                participant_number: "7-001".to_owned(),
                score: "40".to_owned(),
                note: None,
            }])
        );

        assert!(parse_score_sheet(b"\x00\x01\x02", "nilai.csv").is_err());
        assert!(parse_score_sheet(&[0xff, 0xfe], "nilai.csv").is_err());
        assert!(parse_score_sheet(b"No. Peserta,Score\n7-001,40\n", "nilai.pdf").is_err());
        assert!(parse_score_sheet(b"No. Peserta,Score\n7-001,40\n", "nilai.xlsx").is_err());

        let mut over = String::from("No. Peserta,Score\n");
        for i in 0..501 {
            let _ = writeln!(over, "7-{i:03},40");
        }
        assert_eq!(
            parse_score_sheet(over.as_bytes(), "nilai.csv")
                .err()
                .map(|e| e.to_string()),
            Some("Maksimal 500 baris per berkas".to_owned())
        );
    }

    fn sample_built_xlsx() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        Ok(build_score_sheet_xlsx(&ScoreSheetBuildInput {
            subject_name: "Tafsir",
            classroom_name: "VII A",
            offline_kind: Some(ExamOfflineKind::Written),
            max_score: 50.0,
            rows: &[
                OfflineRosterRow {
                    student_id: Uuid::from_u128(1),
                    participant_number: Some("7-001".to_owned()),
                    name: Some("=HYPERLINK(\"http://x\",\"klik\")".to_owned()),
                    state: OfflineStudentState::Scored,
                    raw_score: Some(42.5),
                    note: Some("=1+1".to_owned()),
                    publication: None,
                },
                OfflineRosterRow {
                    student_id: Uuid::from_u128(2),
                    participant_number: Some("7-002".to_owned()),
                    name: Some("Budi".to_owned()),
                    state: OfflineStudentState::Absent,
                    raw_score: None,
                    note: None,
                    publication: None,
                },
            ],
        })?)
    }

    #[test]
    fn round_trips_built_xlsx_and_strips_wide_merge() -> TestResult {
        let built = sample_built_xlsx()?;
        let parsed = parse_score_sheet(&built, "score-sheet-tafsir-vii-a.xlsx")?;
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].row, 5);
        assert_eq!(parsed[0].participant_number, "7-001");
        assert_eq!(parsed[0].score, "42.5");
        assert_eq!(parsed[0].note.as_deref(), Some("'=1+1"));
        assert_eq!(parsed[1].row, 6);
        assert_eq!(parsed[1].score, "TIDAK HADIR");

        let with_merge = zip_replace(&built, "xl/worksheets/sheet1.xml", |xml| {
            xml.replacen(
                "</sheetData>",
                "</sheetData><mergeCells count=\"1\"><mergeCell ref=\"C2:Z50000\"/></mergeCells>",
                1,
            )
        })?;
        assert_eq!(parse_score_sheet(&with_merge, "ok.xlsx")?.len(), 2);
        Ok(())
    }

    #[test]
    fn rejects_malformed_xml_malicious_rels_and_archive_bombs() -> TestResult {
        let built = sample_built_xlsx()?;
        let malformed = zip_replace(&built, "xl/worksheets/sheet1.xml", |xml| {
            xml.replacen(
                "</sheetData>",
                "</sheetData><merge<cols></cols>Cells><mergeCell ref=\"C2:C3\"/></mergeCells>",
                1,
            )
        })?;
        assert_eq!(
            parse_score_sheet(&malformed, "bad.xlsx")
                .err()
                .map(|e| e.to_string()),
            Some("Berkas Excel tidak bisa dibaca".to_owned())
        );

        let external_rel = zip_replace(&built, "xl/_rels/workbook.xml.rels", |xml| {
            xml.replacen(
                "Target=\"worksheets/sheet1.xml\"",
                "Target=\"worksheets/sheet1.xml\" TargetMode=\"External\"",
                1,
            )
        })?;
        assert_eq!(
            parse_score_sheet(&external_rel, "ext.xlsx")
                .err()
                .map(|e| e.to_string()),
            Some("Berkas Excel tidak bisa dibaca".to_owned())
        );

        let mut bomb_cursor = Cursor::new(Vec::new());
        {
            let mut w = ZipWriter::new(&mut bomb_cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for i in 0..1001 {
                w.start_file(format!("p{i}.txt"), opts)?;
                w.write_all(b"x")?;
            }
            w.finish()?;
        }
        assert_eq!(
            parse_score_sheet(&bomb_cursor.into_inner(), "many.xlsx")
                .err()
                .map(|e| e.to_string()),
            Some("Berkas berisi terlalu banyak bagian".to_owned())
        );
        Ok(())
    }
}
