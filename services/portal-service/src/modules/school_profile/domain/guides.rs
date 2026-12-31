use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::{check_count, trim_bounds};

const PILLAR_COUNT: usize = 3;
const MAX_SUPPORT_WAYS: usize = 4;
const MAX_SAFETY_STEPS: usize = 6;
const LONG_NUMBER_DIGITS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileTitledTextDto {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SchoolProfileSafetyGuidesDto {
    pub victim: Vec<String>,
    pub witness: Vec<String>,
    pub parent: Vec<String>,
}

pub(super) fn validate_pillars(
    input: Vec<SchoolProfileTitledTextDto>,
) -> Result<Vec<SchoolProfileTitledTextDto>, AppError> {
    if !input.is_empty() && input.len() != PILLAR_COUNT {
        return Err(AppError::bad_request("THREE_PILLARS_REQUIRED"));
    }
    input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileTitledTextDto {
                title: trim_bounds(&item.title, 1, 40, "pillarTitle")?,
                text: trim_bounds(&item.text, 1, 250, "pillarText")?,
            })
        })
        .collect()
}

pub(super) fn validate_support_ways(
    input: Vec<SchoolProfileTitledTextDto>,
) -> Result<Vec<SchoolProfileTitledTextDto>, AppError> {
    check_count(input.len(), MAX_SUPPORT_WAYS, "supportWays")?;
    input
        .into_iter()
        .map(|item| {
            refuse_long_number(&item.title)?;
            refuse_long_number(&item.text)?;
            Ok(SchoolProfileTitledTextDto {
                title: trim_bounds(&item.title, 1, 40, "supportTitle")?,
                text: trim_bounds(&item.text, 1, 200, "supportText")?,
            })
        })
        .collect()
}

pub(super) fn validate_safety_guides(
    input: SchoolProfileSafetyGuidesDto,
) -> Result<SchoolProfileSafetyGuidesDto, AppError> {
    Ok(SchoolProfileSafetyGuidesDto {
        victim: validate_steps(input.victim)?,
        witness: validate_steps(input.witness)?,
        parent: validate_steps(input.parent)?,
    })
}

fn validate_steps(steps: Vec<String>) -> Result<Vec<String>, AppError> {
    check_count(steps.len(), MAX_SAFETY_STEPS, "safetySteps")?;
    steps
        .into_iter()
        .map(|step| trim_bounds(&step, 1, 200, "safetyStep"))
        .collect()
}

fn refuse_long_number(text: &str) -> Result<(), AppError> {
    let has_long_number = text
        .split(|letter: char| !letter.is_numeric())
        .any(|digits| digits.chars().count() >= LONG_NUMBER_DIGITS);
    if has_long_number {
        return Err(AppError::bad_request("LONG_NUMBER_NOT_ALLOWED"));
    }
    Ok(())
}
