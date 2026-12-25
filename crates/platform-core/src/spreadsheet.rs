use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};
use zip::ZipArchive;

use crate::error::AppError;
use crate::storage::upload_guard::file_too_large;

const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const MAX_UNPACKED_BYTES: u64 = 10 * 1024 * 1024;
const MAX_COLUMNS: usize = 100;

pub fn read_first_sheet(
    bytes: &[u8],
    max_bytes: usize,
    max_rows: usize,
) -> Result<Vec<Vec<Data>>, AppError> {
    assert_safe_file(bytes, max_bytes)?;
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| unreadable())?;
    let sheet = book.sheet_names().into_iter().next().ok_or_else(empty)?;
    let mut cells = book
        .worksheet_cells_reader(&sheet)
        .map_err(|_| unreadable())?;
    let mut rows: BTreeMap<u32, Vec<Data>> = BTreeMap::new();
    while let Some(cell) = cells.next_cell().map_err(|_| unreadable())? {
        let (row, column) = cell.get_position();
        let column = usize::try_from(column).unwrap_or(usize::MAX);
        let value = Data::from(cell.get_value().clone());
        if column >= MAX_COLUMNS || is_blank(&value) {
            continue;
        }
        let values = rows.entry(row).or_default();
        if values.len() <= column {
            values.resize(column + 1, Data::Empty);
        }
        values[column] = value;
        if rows.len() > max_rows + 1 {
            return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", max_rows));
        }
    }
    if rows.len() < 2 || !rows.contains_key(&0) {
        return Err(empty());
    }
    Ok(rows.into_values().collect())
}

pub fn is_blank(cell: &Data) -> bool {
    match cell {
        Data::Empty => true,
        Data::String(text) => text.trim().is_empty(),
        _ => false,
    }
}

fn assert_safe_file(bytes: &[u8], max_bytes: usize) -> Result<(), AppError> {
    if bytes.is_empty() {
        return Err(empty());
    }
    if bytes.len() > max_bytes {
        return Err(file_too_large(max_bytes));
    }
    if !bytes.starts_with(ZIP_MAGIC) {
        return Err(unreadable());
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| unreadable())?;
    let mut unpacked = 0_u64;
    for index in 0..archive.len() {
        let part = archive.by_index_raw(index).map_err(|_| unreadable())?;
        unpacked = unpacked.saturating_add(part.size());
    }
    if unpacked > MAX_UNPACKED_BYTES {
        return Err(AppError::bad_request("EXPANDED_FILE_TOO_LARGE"));
    }
    Ok(())
}

fn empty() -> AppError {
    AppError::bad_request("EMPTY_SPREADSHEET")
}

fn unreadable() -> AppError {
    AppError::bad_request("INVALID_EXCEL_FILE")
}
