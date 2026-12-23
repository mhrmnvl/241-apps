use jiff::civil::Date;
use platform_core::error::AppError;

use super::enums::{AttendanceDriver, SalaryComponentType};

pub const MAX_MONEY_AMOUNT: i64 = 9_999_999_999_999;

const MIN_COMPONENT_NAME_LEN: usize = 2;
const MAX_COMPONENT_NAME_LEN: usize = 100;

pub fn period_end(year: i32, month: u32) -> Result<Date, AppError> {
    if !(1..=12).contains(&month) {
        return Err(AppError::bad_request("INVALID_PERIOD"));
    }
    let y = i16::try_from(year).map_err(|_| {
        AppError::bad_request("INVALID_PERIOD")
    })?;
    let m = i8::try_from(month).map_err(|_| {
        AppError::bad_request("INVALID_PERIOD")
    })?;
    let first = Date::new(y, m, 1).map_err(|_| {
        AppError::bad_request("INVALID_PERIOD")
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
        return Err(AppError::bad_request("INVALID_COMPONENT_CODE"));
    }
    Ok(raw.to_owned())
}

pub fn validate_component_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(MIN_COMPONENT_NAME_LEN..=MAX_COMPONENT_NAME_LEN).contains(&len) {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE").with("field", "salaryComponentName").with("min", MIN_COMPONENT_NAME_LEN).with("max", MAX_COMPONENT_NAME_LEN));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_component_driver(
    comp_type: SalaryComponentType,
    driver: Option<AttendanceDriver>,
) -> Result<(), AppError> {
    match (comp_type, driver) {
        (SalaryComponentType::AttendanceDriven, None) => Err(AppError::unprocessable("DRIVER_REQUIRED")),
        (SalaryComponentType::Base | SalaryComponentType::Allowance, Some(_)) => {
            Err(AppError::unprocessable("DRIVER_FORBIDDEN"))
        }
        _ => Ok(()),
    }
}

fn validate_money_bound(val: i64, code: &str, field: &str) -> Result<(), AppError> {
    if !(0..=MAX_MONEY_AMOUNT).contains(&val) {
        return Err(AppError::unprocessable("AMOUNT_OUT_OF_RANGE").with("field", &field).with("max", MAX_MONEY_AMOUNT));
    }
    Ok(())
}

pub fn validate_assignment_value(
    has_driver: bool,
    amount: Option<i64>,
    rate: Option<i64>,
) -> Result<(), AppError> {
    if has_driver {
        if amount.is_some() {
            return Err(AppError::unprocessable("AMOUNT_FORBIDDEN"));
        }
        let val = rate.ok_or_else(|| {
            AppError::unprocessable("RATE_REQUIRED")
        })?;
        return validate_money_bound(val, "INVALID_RATE", "rate");
    }
    if rate.is_some() {
        return Err(AppError::unprocessable("RATE_FORBIDDEN"));
    }
    let val = amount.ok_or_else(|| {
        AppError::unprocessable("AMOUNT_REQUIRED")
    })?;
    validate_money_bound(val, "INVALID_AMOUNT", "amount")
}
