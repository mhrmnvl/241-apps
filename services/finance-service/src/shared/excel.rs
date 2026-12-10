use std::fmt::Display;

use platform_core::error::AppError;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook, Worksheet};

use crate::platform::identity_lookup::SchoolProfileRef;

pub const XLSX_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const IDR_NUM_FORMAT: &str = "#,##0;(#,##0);\"-\"";
pub const DEFAULT_SCHOOL_NAME: &str = "MTs Persis 241 Al-Ikhlash";

pub fn idr_format() -> Format {
    Format::new().set_num_format(IDR_NUM_FORMAT)
}

pub fn bold_idr_format() -> Format {
    Format::new()
        .set_bold()
        .set_num_format(IDR_NUM_FORMAT)
        .set_border_top(FormatBorder::Thin)
        .set_border_bottom(FormatBorder::Double)
}

pub fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x00E2_E8F0))
        .set_border_top(FormatBorder::Thin)
        .set_border_bottom(FormatBorder::Thin)
}

pub fn write_idr_header(
    sheet: &mut Worksheet,
    profile: Option<&SchoolProfileRef>,
    title: &str,
    subtitle: &str,
    col_count: u16,
) -> Result<u32, AppError> {
    let school_name = profile
        .map(|p| p.name.trim())
        .filter(|name| !name.is_empty())
        .unwrap_or(DEFAULT_SCHOOL_NAME);
    let meta = build_profile_meta(profile);
    let last_col = col_count.saturating_sub(1);

    let name_fmt = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_align(FormatAlign::Center);
    let meta_fmt = Format::new()
        .set_font_size(10)
        .set_align(FormatAlign::Center);
    let title_fmt = Format::new()
        .set_bold()
        .set_font_size(12)
        .set_align(FormatAlign::Center);
    let sub_fmt = Format::new()
        .set_italic()
        .set_font_size(10)
        .set_align(FormatAlign::Center);

    write_centered_row(sheet, 0, last_col, school_name, &name_fmt)?;
    write_centered_row(sheet, 1, last_col, &meta, &meta_fmt)?;
    write_centered_row(sheet, 2, last_col, title, &title_fmt)?;
    write_centered_row(sheet, 3, last_col, subtitle, &sub_fmt)?;
    Ok(5)
}

pub fn write_idr_amount(
    sheet: &mut Worksheet,
    row: u32,
    col: u16,
    amount: i64,
    fmt: &Format,
) -> Result<(), AppError> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "Excel numeric cells use IEEE 754 f64; Rupiah integer amounts stay below 2^53"
    )]
    let value = amount as f64;
    sheet
        .write_number_with_format(row, col, value, fmt)
        .map_err(xlsx_err)?;
    Ok(())
}

pub fn finalize_workbook(mut workbook: Workbook) -> Result<Vec<u8>, AppError> {
    workbook.save_to_buffer().map_err(xlsx_err)
}

fn write_centered_row(
    sheet: &mut Worksheet,
    row: u32,
    last_col: u16,
    text: &str,
    fmt: &Format,
) -> Result<(), AppError> {
    if last_col == 0 {
        sheet
            .write_string_with_format(row, 0, text, fmt)
            .map_err(xlsx_err)?;
    } else {
        sheet
            .merge_range(row, 0, row, last_col, text, fmt)
            .map_err(xlsx_err)?;
    }
    Ok(())
}

fn build_profile_meta(profile: Option<&SchoolProfileRef>) -> String {
    let Some(p) = profile else {
        return String::new();
    };
    let mut parts = Vec::new();
    if let Some(addr) = p
        .address
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        parts.push(addr.to_owned());
    }
    if let Some(npsn) = p.npsn.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("NPSN: {npsn}"));
    }
    if let Some(nsm) = p.nsm.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("NSM: {nsm}"));
    }
    if let Some(phone) = p.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("Telp: {phone}"));
    }
    parts.join(" | ")
}

fn xlsx_err(err: impl Display) -> AppError {
    AppError::internal(format!("xlsx write error: {err}"))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use calamine::{Data, Reader, Xlsx};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn writes_letterhead_and_integer_idr_amount_readable_by_calamine() -> TestResult {
        let mut workbook = Workbook::new();
        let sheet = workbook.add_worksheet();
        sheet.set_name("Laporan")?;
        let profile = SchoolProfileRef {
            name: "MTs Persis 241 Al-Ikhlash".to_owned(),
            email: None,
            phone: Some("022-123456".to_owned()),
            nsm: Some("121232040001".to_owned()),
            npsn: Some("20278001".to_owned()),
            address: Some("Bandung".to_owned()),
        };
        let next_row = write_idr_header(
            sheet,
            Some(&profile),
            "Buku Kas",
            "Periode 2026-12-01 s.d. 2026-12-31",
            3,
        )?;
        assert_eq!(next_row, 5);
        let fmt = idr_format();
        write_idr_amount(sheet, next_row, 2, 150_000, &fmt)?;
        let bytes = finalize_workbook(workbook)?;

        let mut reader = Xlsx::new(Cursor::new(bytes))?;
        let range = reader.worksheet_range("Laporan")?;
        assert_eq!(
            range.get((0, 0)),
            Some(&Data::String("MTs Persis 241 Al-Ikhlash".to_owned()))
        );
        assert_eq!(
            range.get((2, 0)),
            Some(&Data::String("Buku Kas".to_owned()))
        );
        assert_eq!(range.get((5, 2)), Some(&Data::Float(150_000.0)));
        Ok(())
    }
}
