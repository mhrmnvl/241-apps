use serde::{Deserialize, Deserializer};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

fn deserialize_optional_uuid<'de, D>(deserializer: D) -> Result<Option<Uuid>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw: Option<String> = Option::deserialize(deserializer)?;
    match raw {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Uuid::parse_str(trimmed)
                    .map(Some)
                    .map_err(serde::de::Error::custom)
            }
        }
    }
}

fn deserialize_optional_i64<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw: Option<String> = Option::deserialize(deserializer)?;
    match raw {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                trimmed
                    .parse::<i64>()
                    .map(Some)
                    .map_err(serde::de::Error::custom)
            }
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListClassroomsQuery {
    pub academic_year_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InternalClassroomListQuery {
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    pub academic_year_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    pub grade_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InternalGradeLevelsQuery {
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    pub academic_year_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SupervisedClassroomsQuery {
    pub employee_id: Uuid,
    pub semester_id: Uuid,
}

#[expect(
    clippy::struct_field_names,
    reason = "query parameters map to employeeId, classroomId, and semesterId"
)]
#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SupervisesClassroomQuery {
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextQuery {
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    pub semester_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_i64")]
    pub subject_limit: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomIdsRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListClassroomSupervisorsQuery {
    pub classroom_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListClassroomStructuresQuery {
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}
