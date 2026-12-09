use platform_core::error::AppError;

use crate::modules::promotions::domain::{PromotionInput, PromotionPreviewDto, compute_preview};

pub(crate) fn execute(input: &PromotionInput) -> Result<PromotionPreviewDto, AppError> {
    compute_preview(input)
}
