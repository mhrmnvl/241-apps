use chrono::NaiveDate;
use platform_core::error::AppError;

use crate::shared::enums::DiscountType;
use crate::shared::money::compute_percentage_half_up;

#[must_use]
pub fn compute_concession_amount(
    item_amount: i64,
    discount_type: DiscountType,
    discount_value: i64,
) -> i64 {
    if item_amount <= 0 || discount_value <= 0 {
        return 0;
    }
    match discount_type {
        DiscountType::FixedAmount => discount_value.min(item_amount),
        DiscountType::Percentage => compute_percentage_half_up(item_amount, discount_value),
    }
}

pub fn assert_valid_concession_rule(
    discount_type: DiscountType,
    discount_value: i64,
    effective_from: NaiveDate,
    effective_to: Option<NaiveDate>,
) -> Result<(), AppError> {
    match discount_type {
        DiscountType::Percentage if !(1..=100).contains(&discount_value) => {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                "Nilai potongan persentase harus antara 1 sampai 100",
            ));
        }
        DiscountType::FixedAmount if discount_value <= 0 => {
            return Err(AppError::bad_request_code(
                "INVALID_FEE_CONFIGURATION",
                "Nilai potongan nominal tetap harus lebih besar dari nol",
            ));
        }
        DiscountType::Percentage | DiscountType::FixedAmount => {}
    }
    if let Some(end_date) = effective_to
        && end_date < effective_from
    {
        return Err(AppError::bad_request_code(
            "INVALID_FEE_CONFIGURATION",
            "effectiveTo harus sama dengan atau setelah effectiveFrom",
        ));
    }
    Ok(())
}
