use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::positions::domain::PositionDto;
use crate::shared::date::parse_flexible_date;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EmployeePositionDto {
    pub id: Uuid,
    pub position_id: Uuid,
    pub hire_date: NaiveDate,
    pub is_primary: bool,
    pub position: PositionDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateEmployeePositionInput {
    pub position_id: Uuid,
    pub hire_date: String,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEmployeePositionInput {
    pub hire_date: Option<String>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ValidatedCreateEmployeePosition {
    pub position_id: Uuid,
    pub hire_date: NaiveDate,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ValidatedUpdateEmployeePosition {
    pub hire_date: Option<NaiveDate>,
    pub is_primary: Option<bool>,
}

pub(super) fn validate_create(
    input: &CreateEmployeePositionInput,
) -> Result<ValidatedCreateEmployeePosition, AppError> {
    let hire_date = parse_flexible_date(&input.hire_date)?;
    Ok(ValidatedCreateEmployeePosition {
        position_id: input.position_id,
        hire_date,
        is_primary: input.is_primary.unwrap_or(false),
    })
}

pub(super) fn validate_update(
    input: &UpdateEmployeePositionInput,
) -> Result<ValidatedUpdateEmployeePosition, AppError> {
    let hire_date = input
        .hire_date
        .as_deref()
        .map(parse_flexible_date)
        .transpose()?;
    Ok(ValidatedUpdateEmployeePosition {
        hire_date,
        is_primary: input.is_primary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_create_defaults_is_primary_false_and_parses_rfc3339() {
        let input = CreateEmployeePositionInput {
            position_id: Uuid::new_v4(),
            hire_date: "2025-07-01T00:00:00Z".to_owned(),
            is_primary: None,
        };
        let validated = validate_create(&input);
        assert!(validated.is_ok());
        if let Ok(v) = validated {
            assert!(!v.is_primary);
            assert_eq!(v.hire_date.to_string(), "2025-07-01");
        }
    }

    #[test]
    fn validate_update_rejects_invalid_date() {
        let input = UpdateEmployeePositionInput {
            hire_date: Some("not-a-date".to_owned()),
            is_primary: Some(true),
        };
        assert!(validate_update(&input).is_err());
    }
}
