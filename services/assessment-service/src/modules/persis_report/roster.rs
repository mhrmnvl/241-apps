use platform_core::error::AppError;
use rust_xlsxwriter::{Format, Workbook, XlsxError};

use super::class_data::ClassStudent;

const MAX_STUDENTS: usize = 50;

fn write_workbook(students: &[ClassStudent]) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Roster Santri")?;
    let bold = Format::new().set_bold();
    let text = Format::new().set_num_format("@");
    sheet.set_column_width(0, 16)?;
    sheet.set_column_width(1, 40)?;
    sheet.write_string_with_format(0, 0, "NIS", &bold)?;
    sheet.write_string_with_format(0, 1, "Nama Santri", &bold)?;
    for (row, student) in (1_u32..).zip(students) {
        sheet.write_string_with_format(row, 0, &student.number, &text)?;
        sheet.write_string(row, 1, &student.name)?;
    }
    workbook.save_to_buffer()
}

pub(super) fn build_roster(students: &[ClassStudent]) -> Result<Vec<u8>, AppError> {
    if students.len() > MAX_STUDENTS {
        return Err(AppError::bad_request("PERSIS_CLASS_TOO_LARGE").with("max", MAX_STUDENTS));
    }
    write_workbook(students).map_err(|err| AppError::internal(format!("roster workbook: {err}")))
}
