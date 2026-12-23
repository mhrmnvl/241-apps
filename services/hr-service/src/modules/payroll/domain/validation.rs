use jiff::civil::Date;
use platform_core::error::AppError;

use super::enums::{AttendanceDriver, SalaryComponentType};
use crate::modules::payroll::error::PayrollHttpError;

pub const MAX_MONEY_AMOUNT: i64 = 9_999_999_999_999;

const MIN_COMPONENT_NAME_LEN: usize = 2;
const MAX_COMPONENT_NAME_LEN: usize = 100;

pub fn period_end(year: i32, month: u32) -> Result<Date, AppError> {
    if !(1..=12).contains(&month) {
        return Err(AppError::bad_request_code(
            "INVALID_PERIOD",
            "Bulan penggajian tidak valid",
        ));
    }
    let y = i16::try_from(year).map_err(|_| {
        AppError::bad_request_code("INVALID_PERIOD", "Tahun penggajian tidak valid")
    })?;
    let m = i8::try_from(month).map_err(|_| {
        AppError::bad_request_code("INVALID_PERIOD", "Bulan penggajian tidak valid")
    })?;
    let first = Date::new(y, m, 1).map_err(|_| {
        AppError::bad_request_code("INVALID_PERIOD", "Periode penggajian tidak valid")
    })?;
    Ok(first.last_of_month())
}

pub fn validate_component_code(raw: &str) -> Result<String, AppError> {
    let bytes = raw.as_bytes();
    let valid_len = (2..=30).contains(&bytes.len());
    let valid_chars = bytes.first().is_some_and(u8::is_ascii_uppercase)
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_');
    if !valid_len || !valid_chars {
        return Err(AppError::bad_request_code(
            "INVALID_COMPONENT_CODE",
            "Kode harus berupa huruf besar, angka, dan garis bawah, misalnya TUNJANGAN_MAKAN",
        ));
    }
    Ok(raw.to_owned())
}

pub fn validate_component_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_COMPONENT_NAME_LEN..=MAX_COMPONENT_NAME_LEN).contains(&len) {
        return Err(AppError::bad_request_code(
            "INVALID_COMPONENT_NAME",
            format!(
                "Nama komponen gaji harus {MIN_COMPONENT_NAME_LEN} sampai {MAX_COMPONENT_NAME_LEN} karakter"
            ),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_component_driver(
    comp_type: SalaryComponentType,
    driver: Option<AttendanceDriver>,
) -> Result<(), PayrollHttpError> {
    match (comp_type, driver) {
        (SalaryComponentType::AttendanceDriven, None) => Err(PayrollHttpError::unprocessable(
            "DRIVER_REQUIRED",
            "Komponen berbasis kehadiran harus memiliki dasar hitung kehadiran.",
        )),
        (SalaryComponentType::Base | SalaryComponentType::Allowance, Some(_)) => {
            Err(PayrollHttpError::unprocessable(
                "DRIVER_FORBIDDEN",
                "Dasar hitung kehadiran hanya untuk komponen berbasis kehadiran atau potongan.",
            ))
        }
        _ => Ok(()),
    }
}

fn validate_money_bound(val: i64, code: &str, field: &str) -> Result<(), PayrollHttpError> {
    if !(0..=MAX_MONEY_AMOUNT).contains(&val) {
        return Err(PayrollHttpError::unprocessable(
            code,
            format!("{field} harus antara 0 dan {MAX_MONEY_AMOUNT}"),
        ));
    }
    Ok(())
}

pub fn validate_assignment_value(
    has_driver: bool,
    amount: Option<i64>,
    rate: Option<i64>,
) -> Result<(), PayrollHttpError> {
    if has_driver {
        if amount.is_some() {
            return Err(PayrollHttpError::unprocessable(
                "AMOUNT_FORBIDDEN",
                "Komponen berbasis kehadiran diisi tarif, bukan nominal.",
            ));
        }
        let val = rate.ok_or_else(|| {
            PayrollHttpError::unprocessable(
                "RATE_REQUIRED",
                "Tarif komponen berbasis kehadiran wajib diisi.",
            )
        })?;
        return validate_money_bound(val, "INVALID_RATE", "Tarif");
    }
    if rate.is_some() {
        return Err(PayrollHttpError::unprocessable(
            "RATE_FORBIDDEN",
            "Komponen tetap diisi nominal, bukan tarif.",
        ));
    }
    let val = amount.ok_or_else(|| {
        PayrollHttpError::unprocessable("AMOUNT_REQUIRED", "Nominal komponen tetap wajib diisi.")
    })?;
    validate_money_bound(val, "INVALID_AMOUNT", "Nominal")
}
