use std::fmt::Display;
use std::str::FromStr;

use platform_core::error::AppError;
use serde::de::value::StrDeserializer;
use serde::{Deserialize, Deserializer, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub use crate::platform::academic_lookup::{AcademicYearRef, ClassroomRef, GradeRef, SemesterRef};
pub use crate::platform::admission_lookup::{AdmissionApplicationRef, AdmissionStatusFilter};
pub use crate::platform::student_lookup::{StudentLookupRef, StudentStatusFilter};

pub const MIN_REFERENCE_LIMIT: i64 = 1;
pub const MAX_REFERENCE_LIMIT: i64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

impl AcademicYearRefDto {
    #[must_use]
    pub fn from_ref(item: AcademicYearRef, is_active: bool) -> Self {
        Self {
            id: item.id,
            name: item.name,
            is_active,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListClassroomsQuery {
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub academic_year_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SearchStudentsQuery {
    #[serde(default, deserialize_with = "deserialize_opt_string")]
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_enum")]
    pub status: Option<StudentStatusFilter>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub grade_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub classroom_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SearchApplicantsQuery {
    #[serde(default, deserialize_with = "deserialize_opt_string")]
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_enum")]
    pub status: Option<AdmissionStatusFilter>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub wave_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_opt_from_str")]
    pub limit: Option<i64>,
}

pub(super) fn validate_optional_limit(limit: Option<i64>) -> Result<Option<i64>, AppError> {
    if let Some(val) = limit
        && !(MIN_REFERENCE_LIMIT..=MAX_REFERENCE_LIMIT).contains(&val)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "limit")
            .with("min", MIN_REFERENCE_LIMIT)
            .with("max", MAX_REFERENCE_LIMIT));
    }
    Ok(limit)
}

fn deserialize_opt_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    Ok(raw
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty()))
}

fn deserialize_opt_from_str<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: Display,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    let Some(trimmed) = raw
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    trimmed
        .parse::<T>()
        .map(Some)
        .map_err(serde::de::Error::custom)
}

fn deserialize_opt_enum<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    let Some(trimmed) = raw
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };
    T::deserialize(StrDeserializer::<D::Error>::new(trimmed)).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_reference_limit_bounds() -> TestResult {
        assert_eq!(validate_optional_limit(None)?, None);
        assert_eq!(validate_optional_limit(Some(1))?, Some(1));
        assert_eq!(validate_optional_limit(Some(1000))?, Some(1000));
        assert!(validate_optional_limit(Some(0)).is_err());
        assert!(validate_optional_limit(Some(1001)).is_err());
        Ok(())
    }

    #[test]
    fn deserializes_blank_query_values_as_none() -> TestResult {
        let students: SearchStudentsQuery = serde_json::from_value(serde_json::json!({
            "search": "  ",
            "status": "",
            "gradeId": "",
            "classroomId": " ",
            "limit": " "
        }))?;
        assert!(students.search.is_none());
        assert!(students.status.is_none());
        assert!(students.grade_id.is_none());
        assert!(students.classroom_id.is_none());
        assert!(students.limit.is_none());

        let parsed: SearchApplicantsQuery = serde_json::from_value(serde_json::json!({
            "search": " Budi ",
            "status": "ACCEPTED",
            "limit": "25"
        }))?;
        assert_eq!(parsed.search.as_deref(), Some("Budi"));
        assert_eq!(parsed.status, Some(AdmissionStatusFilter::Accepted));
        assert_eq!(parsed.limit, Some(25));
        Ok(())
    }
}
