use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

use platform_core::error::AppError;
use calamine::{DataRef, Dimensions, Xlsx};
use platform_core::time::excel_serial_to_iso_datetime;

use crate::modules::question_imports::xlsx_guard::{UNREADABLE_XLSX, WIDE_MERGE};

const MAX_MERGE_COL: u32 = 25;
const MAX_MERGE_ROW: u32 = 2_000;
const MAX_MERGED_CELLS: usize = 5_000;

pub(super) type SparseSheet = BTreeMap<u32, HashMap<u32, String>>;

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
        DataRef::DateTime(dt) => excel_serial_to_iso_datetime(dt.as_f64()).unwrap_or_default(),
        DataRef::Error(_) | DataRef::Empty => String::new(),
    }
}

fn expand_merges(rows: &mut SparseSheet, merges: &[Dimensions]) -> Result<(), AppError> {
    let mut total_merged = 0_usize;
    for dim in merges {
        if dim.start.1 > MAX_MERGE_COL
            || dim.end.1 > MAX_MERGE_COL
            || dim.start.0 >= MAX_MERGE_ROW
            || dim.end.0 >= MAX_MERGE_ROW
        {
            return Err(AppError::bad_request(WIDE_MERGE));
        }
        let height = usize::try_from(dim.end.0.abs_diff(dim.start.0))
            .unwrap_or(usize::MAX)
            .saturating_add(1);
        let width = usize::try_from(dim.end.1.abs_diff(dim.start.1))
            .unwrap_or(usize::MAX)
            .saturating_add(1);
        total_merged = total_merged.saturating_add(height.saturating_mul(width));
        if total_merged > MAX_MERGED_CELLS {
            return Err(AppError::bad_request(WIDE_MERGE));
        }
        let master = rows
            .get(&dim.start.0)
            .and_then(|r| r.get(&dim.start.1))
            .cloned();
        let Some(val) = master else {
            continue;
        };
        let (r0, r1) = (dim.start.0.min(dim.end.0), dim.start.0.max(dim.end.0));
        let (c0, c1) = (dim.start.1.min(dim.end.1), dim.start.1.max(dim.end.1));
        for r in r0..=r1 {
            for c in c0..=c1 {
                if (r, c) != dim.start {
                    rows.entry(r)
                        .or_default()
                        .entry(c)
                        .or_insert_with(|| val.clone());
                }
            }
        }
    }
    Ok(())
}

pub(super) fn read_sparse_sheet(
    book: &mut Xlsx<Cursor<&[u8]>>,
    sheet_name: &str,
) -> Result<SparseSheet, AppError> {
    let merges = book
        .merge_cells_by_sheet_name(sheet_name)
        .unwrap_or_default();
    let mut reader = book
        .worksheet_cells_reader(sheet_name)
        .map_err(|_| AppError::bad_request(UNREADABLE_XLSX))?;
    let mut rows: SparseSheet = BTreeMap::new();
    while let Some(cell) = reader
        .next_cell()
        .map_err(|_| AppError::bad_request(UNREADABLE_XLSX))?
    {
        let text = data_ref_to_string(cell.get_value());
        if !text.is_empty() {
            let (r, c) = cell.get_position();
            rows.entry(r).or_default().insert(c, text);
        }
    }
    expand_merges(&mut rows, &merges)?;
    Ok(rows)
}
