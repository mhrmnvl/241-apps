use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::{check_range, refuse_repeats};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SchoolOutfit {
    WhiteBrown,
    BlueGold,
    LogoBatik,
    Scout,
    Blazer,
    Sports,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileUniformDto {
    #[schema(minimum = 1, maximum = 7)]
    pub day_of_week: i32,
    pub outfit: SchoolOutfit,
}

pub(super) fn validate_uniforms(
    mut uniforms: Vec<SchoolProfileUniformDto>,
) -> Result<Vec<SchoolProfileUniformDto>, AppError> {
    for item in &uniforms {
        check_range(item.day_of_week, 1, 7, "uniformDay")?;
    }
    refuse_repeats(uniforms.iter().map(|item| item.day_of_week), "uniformDay")?;
    uniforms.sort_unstable_by_key(|item| item.day_of_week);
    Ok(uniforms)
}
