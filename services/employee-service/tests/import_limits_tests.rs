use employee_service::shared::excel::parser::parse_employees_xlsx;
use platform_core::error::AppError;
use rust_xlsxwriter::{Workbook, XlsxError};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const LAST_ROW: u32 = 1_048_575;
const LAST_COLUMN: u16 = 16_383;

fn workbook_with(
    fill: impl FnOnce(&mut rust_xlsxwriter::Worksheet) -> Result<(), XlsxError>,
) -> Result<Vec<u8>, XlsxError> {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.write_row(0, 0, ["Nama", "NIK"])?;
    sheet.write_row(1, 0, ["Ahmad", "1234567890"])?;
    fill(sheet)?;
    book.save_to_buffer()
}

fn refusal_of(bytes: &[u8]) -> Option<String> {
    parse_employees_xlsx(bytes)
        .err()
        .map(AppError::into_refusal)
        .map(|refusal| refusal.code)
}

#[test]
fn a_stray_value_in_the_last_cell_does_not_fill_the_memory() -> TestResult {
    let bytes = workbook_with(|sheet| sheet.write_string(LAST_ROW, LAST_COLUMN, "x").map(|_| ()))?;
    let rows = parse_employees_xlsx(&bytes)?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Ahmad");
    Ok(())
}

#[test]
fn a_small_file_that_unpacks_to_a_huge_one_is_refused() -> TestResult {
    let long = "a".repeat(32_000);
    let bytes = workbook_with(|sheet| {
        for row in 2..400 {
            sheet.write_string(row, 0, format!("{row}{long}"))?;
        }
        Ok(())
    })?;
    assert!(bytes.len() < 1024 * 1024);
    assert_eq!(
        refusal_of(&bytes).as_deref(),
        Some("EXPANDED_FILE_TOO_LARGE")
    );
    Ok(())
}

#[test]
fn more_than_a_thousand_rows_are_refused() -> TestResult {
    let bytes = workbook_with(|sheet| {
        for row in 2..=1_001 {
            sheet.write_string(row, 0, "Ahmad")?;
        }
        Ok(())
    })?;
    assert_eq!(refusal_of(&bytes).as_deref(), Some("TOO_MANY_ROWS"));
    Ok(())
}
