use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx};
use platform_core::time::excel_serial_to_iso_datetime;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{OFFLINE_IMPORT_MAX_BYTES, SCORE_SHEET_NAME};
use crate::shared::archive_guard::{ArchiveLimits, DEFAULT_XML_BUDGET};
use crate::shared::xlsx_guard::{
    CountedPartLimit, UNREADABLE_XLSX, XlsxGuardConfig, sanitize_xlsx,
};

use super::{RAW_ROW_LIMIT, TOO_MANY_ROWS, Table};

const MAX_SHEET_ELEMENTS: usize = 60_000;
const OFFLINE_TOO_BIG: &str = "Berkas terlalu besar untuk diimpor";

const OFFLINE_LIMITS: ArchiveLimits = ArchiveLimits {
    part_bytes: OFFLINE_IMPORT_MAX_BYTES as u64,
    total_bytes: 4 * OFFLINE_IMPORT_MAX_BYTES as u64,
    max_sheets: 3,
    message: OFFLINE_TOO_BIG,
};

const OFFLINE_COUNTED_PARTS: &[CountedPartLimit<'static>] = &[
    CountedPartLimit {
        part: "xl/sharedStrings.xml",
        max_elements: 150_000,
        message: OFFLINE_TOO_BIG,
    },
    CountedPartLimit {
        part: "xl/styles.xml",
        max_elements: 20_000,
        message: OFFLINE_TOO_BIG,
    },
];

const OFFLINE_SHEET_LAYOUT: &[&str] = &[
    "mergeCells",
    "cols",
    "dataValidations",
    "conditionalFormatting",
    "hyperlinks",
    "drawing",
    "legacyDrawing",
    "legacyDrawingHF",
    "picture",
    "tableParts",
    "extLst",
];

const OFFLINE_BOOK_LAYOUT: &[&str] = &["definedNames"];

const OFFLINE_XLSX_CONFIG: XlsxGuardConfig<'static> = XlsxGuardConfig {
    xml_budget: &DEFAULT_XML_BUDGET,
    archive_limits: Some(&OFFLINE_LIMITS),
    max_worksheets: None,
    max_worksheet_bytes: None,
    counted_parts: OFFLINE_COUNTED_PARTS,
    sheet_layout_drop: OFFLINE_SHEET_LAYOUT,
    book_layout_drop: OFFLINE_BOOK_LAYOUT,
};

#[derive(Default)]
struct OfflineSheetTally {
    elements: usize,
    rows: usize,
}

fn tally_offline_sheet(local: &str, tally: &mut OfflineSheetTally) -> Result<(), ExamError> {
    tally.elements += 1;
    if local == "row" {
        tally.rows += 1;
        if tally.rows > RAW_ROW_LIMIT {
            return Err(ExamError::bad_request(TOO_MANY_ROWS));
        }
    }
    if tally.elements > MAX_SHEET_ELEMENTS {
        return Err(ExamError::bad_request(TOO_MANY_ROWS));
    }
    Ok(())
}

fn prepare_offline_xlsx(bytes: &[u8]) -> Result<Vec<u8>, ExamError> {
    let mut tally = OfflineSheetTally::default();
    sanitize_xlsx(bytes, &OFFLINE_XLSX_CONFIG, |local, _| {
        tally_offline_sheet(local, &mut tally)
    })
}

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
        DataRef::SharedString(s) => (*s).trim().to_owned(),
        DataRef::String(s) | DataRef::DateTimeIso(s) | DataRef::DurationIso(s) => {
            s.trim().to_owned()
        }
        DataRef::Int(i) => i.to_string(),
        DataRef::Float(f) => format_float(*f),
        DataRef::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
        DataRef::DateTime(dt) => excel_serial_to_iso_datetime(dt.as_f64()).unwrap_or_default(),
        DataRef::Error(_) | DataRef::Empty => String::new(),
    }
}

pub(super) struct XlsxTable {
    rows: BTreeMap<u32, HashMap<u32, String>>,
    row_count: usize,
}

impl Table for XlsxTable {
    fn row_count(&self) -> usize {
        self.row_count
    }

    fn cell(&self, row: usize, column: usize) -> String {
        let Ok(r) = u32::try_from(row.saturating_sub(1)) else {
            return String::new();
        };
        let Ok(c) = u32::try_from(column.saturating_sub(1)) else {
            return String::new();
        };
        self.rows
            .get(&r)
            .and_then(|cols| cols.get(&c))
            .cloned()
            .unwrap_or_default()
    }
}

pub(super) fn read_xlsx(bytes: &[u8]) -> Result<XlsxTable, ExamError> {
    let cleaned = prepare_offline_xlsx(bytes)?;
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(cleaned.as_slice()))
        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let names = book.sheet_names();
    let sheet_name = if names.iter().any(|n| n == SCORE_SHEET_NAME) {
        SCORE_SHEET_NAME.to_owned()
    } else {
        names
            .into_iter()
            .next()
            .ok_or_else(|| ExamError::bad_request("Berkas Excel tidak berisi lembar"))?
    };
    let mut reader = book
        .worksheet_cells_reader(&sheet_name)
        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?;
    let mut rows: BTreeMap<u32, HashMap<u32, String>> = BTreeMap::new();
    let mut max_row: usize = 0;
    while let Some(cell) = reader
        .next_cell()
        .map_err(|_| ExamError::bad_request(UNREADABLE_XLSX))?
    {
        let text = data_ref_to_string(cell.get_value());
        if !text.is_empty() {
            let (r, c) = cell.get_position();
            let one_based = usize::try_from(r).unwrap_or(usize::MAX).saturating_add(1);
            if one_based > RAW_ROW_LIMIT {
                return Err(ExamError::bad_request(TOO_MANY_ROWS));
            }
            max_row = max_row.max(one_based);
            rows.entry(r).or_default().insert(c, text);
        }
    }
    Ok(XlsxTable {
        rows,
        row_count: max_row,
    })
}
