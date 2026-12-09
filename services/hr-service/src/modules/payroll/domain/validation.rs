use chrono::NaiveDate;
use platform_core::error::AppError;

use super::enums::{AttendanceDriver, SalaryComponentType};
use crate::modules::payroll::error::PayrollHttpError;

pub const MAX_MONEY_AMOUNT: i64 = 9_999_999_999_999;

const MIN_COMPONENT_NAME_LEN: usize = 2;
const MAX_COMPONENT_NAME_LEN: usize = 100;

pub fn period_end(year: i32, month: u32) -> Result<NaiveDate, AppError> {
    if !(1..=12).contains(&month) {
        return Err(AppError::bad_request_code(
            "INVALID_PERIOD",
            format!("Invalid payroll month: {month}"),
        ));
    }
    let (next_year, next_month) = if month == 12 {
        let ny = year
            .checked_add(1)
            .ok_or_else(|| AppError::bad_request_code("INVALID_PERIOD", "Invalid payroll year"))?;
        (ny, 1)
    } else {
        (year, month + 1)
    };
    let first_of_next = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .ok_or_else(|| AppError::bad_request_code("INVALID_PERIOD", "Invalid payroll period"))?;
    first_of_next
        .pred_opt()
        .ok_or_else(|| AppError::bad_request_code("INVALID_PERIOD", "Invalid payroll period"))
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
            "code must be UPPER_SNAKE_CASE",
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
            "An attendance-driven component needs a driver.",
        )),
        (SalaryComponentType::Base | SalaryComponentType::Allowance, Some(_)) => {
            Err(PayrollHttpError::unprocessable(
                "DRIVER_FORBIDDEN",
                "Only an attendance-driven component or a deduction may have a driver.",
            ))
        }
        _ => Ok(()),
    }
}

fn validate_money_bound(val: i64, code: &str, field: &str) -> Result<(), PayrollHttpError> {
    if !(0..=MAX_MONEY_AMOUNT).contains(&val) {
        return Err(PayrollHttpError::unprocessable(
            code,
            format!("{field} must be between 0 and {MAX_MONEY_AMOUNT}"),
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
                "Attendance-driven component takes a rate, not an amount.",
            ));
        }
        let val = rate.ok_or_else(|| {
            PayrollHttpError::unprocessable(
                "RATE_REQUIRED",
                "Attendance-driven component needs a rate.",
            )
        })?;
        return validate_money_bound(val, "INVALID_RATE", "rate");
    }
    if rate.is_some() {
        return Err(PayrollHttpError::unprocessable(
            "RATE_FORBIDDEN",
            "Fixed component takes an amount, not a rate.",
        ));
    }
    let val = amount.ok_or_else(|| {
        PayrollHttpError::unprocessable("AMOUNT_REQUIRED", "Fixed component needs an amount.")
    })?;
    validate_money_bound(val, "INVALID_AMOUNT", "amount")
}
