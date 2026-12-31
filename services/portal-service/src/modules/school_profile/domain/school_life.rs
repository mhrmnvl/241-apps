use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::{check_count, trim_bounds};

const MAX_ORGANIZATIONS: usize = 8;
const MAX_MILESTONES: usize = 5;
const MAX_LETTERS: usize = 6;
const MAX_LETTER_NEEDS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileOrganizationDto {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileMilestoneDto {
    pub year: String,
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileLetterDto {
    pub name: String,
    pub needs: Vec<String>,
}

pub(super) fn validate_organizations(
    input: Vec<SchoolProfileOrganizationDto>,
) -> Result<Vec<SchoolProfileOrganizationDto>, AppError> {
    check_count(input.len(), MAX_ORGANIZATIONS, "organizations")?;
    input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileOrganizationDto {
                name: trim_bounds(&item.name, 1, 60, "organizationName")?,
                text: trim_bounds(&item.text, 1, 500, "organizationText")?,
            })
        })
        .collect()
}

pub(super) fn validate_milestones(
    input: Vec<SchoolProfileMilestoneDto>,
) -> Result<Vec<SchoolProfileMilestoneDto>, AppError> {
    check_count(input.len(), MAX_MILESTONES, "milestones")?;
    input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileMilestoneDto {
                year: trim_bounds(&item.year, 1, 20, "milestoneYear")?,
                title: trim_bounds(&item.title, 1, 60, "milestoneTitle")?,
                text: trim_bounds(&item.text, 1, 400, "milestoneText")?,
            })
        })
        .collect()
}

pub(super) fn validate_letters(
    input: Vec<SchoolProfileLetterDto>,
) -> Result<Vec<SchoolProfileLetterDto>, AppError> {
    check_count(input.len(), MAX_LETTERS, "letters")?;
    input.into_iter().map(validate_letter).collect()
}

fn validate_letter(letter: SchoolProfileLetterDto) -> Result<SchoolProfileLetterDto, AppError> {
    check_count(letter.needs.len(), MAX_LETTER_NEEDS, "letterNeeds")?;
    if letter.needs.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "letterNeeds"));
    }
    Ok(SchoolProfileLetterDto {
        name: trim_bounds(&letter.name, 1, 60, "letterName")?,
        needs: letter
            .needs
            .into_iter()
            .map(|need| trim_bounds(&need, 1, 100, "letterNeed"))
            .collect::<Result<_, _>>()?,
    })
}
