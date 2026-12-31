use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::{refuse_repeats, trim_bounds};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SchoolBuilding {
    Mosque,
    Classrooms,
    Laboratory,
    Clinic,
    Library,
    Office,
    Field,
    Canteen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileFacilityDto {
    pub building: SchoolBuilding,
    pub name: String,
    pub text: String,
}

pub(super) fn validate_facilities(
    input: Vec<SchoolProfileFacilityDto>,
) -> Result<Vec<SchoolProfileFacilityDto>, AppError> {
    refuse_repeats(input.iter().map(|item| item.building), "building")?;
    input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileFacilityDto {
                building: item.building,
                name: trim_bounds(&item.name, 1, 40, "facilityName")?,
                text: trim_bounds(&item.text, 1, 200, "facilityText")?,
            })
        })
        .collect()
}
