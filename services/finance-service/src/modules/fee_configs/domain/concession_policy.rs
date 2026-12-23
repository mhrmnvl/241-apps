use jiff::civil::Date;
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
    effective_from: Date,
    effective_to: Option<Date>,
) -> Result<(), AppError> {
    match discount_type {
        DiscountType::Percentage if !(1..=100).contains(&discount_value) => {
            return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", "discountPercent")
                .with("min", 1)
                .with("max", 100));
        }
        DiscountType::FixedAmount if discount_value <= 0 => {
            return Err(AppError::bad_request("FIELD_NOT_POSITIVE").with("field", "discountAmount"));
        }
        DiscountType::Percentage | DiscountType::FixedAmount => {}
    }
    if let Some(end_date) = effective_to
        && end_date < effective_from
    {
        return Err(AppError::bad_request("END_DATE_BEFORE_START"));
    }
    Ok(())
}
