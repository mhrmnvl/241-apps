use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::platform::profile_lookup::ProfileSummary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternDto {
    pub id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub grace_minutes: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternDayDto {
    pub id: Uuid,
    pub work_pattern_id: Uuid,
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternWithDaysDto {
    pub id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub grace_minutes: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub days: Vec<WorkPatternDayDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkPatternInput {
    pub name: String,
    pub grace_minutes: i32,
    #[serde(default)]
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWorkPatternInput {
    pub name: Option<String>,
    pub grace_minutes: Option<i32>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternDayInput {
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceWorkPatternDaysInput {
    pub days: Vec<WorkPatternDayInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternAssignmentHolderDto {
    pub id: Uuid,
    pub identifier: String,
    pub display_name: Option<String>,
}

impl WorkPatternAssignmentHolderDto {
    pub fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        match profile {
            Some(found) => Self {
                id: user_id,
                identifier: found.identifier.clone(),
                display_name: Some(found.name.clone()),
            },
            None => Self {
                id: user_id,
                identifier: String::new(),
                display_name: None,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WorkPatternAssignmentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub work_pattern_id: Uuid,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub pattern_name: String,
    pub holder: WorkPatternAssignmentHolderDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkPatternAssignmentInput {
    pub user_id: Uuid,
    pub work_pattern_id: Uuid,
    pub effective_from: String,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListAssignmentsQuery {
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NonWorkingDayDto {
    pub id: Uuid,
    pub date: NaiveDate,
    pub name: String,
    pub source_calendar_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NonWorkingDayImportDto {
    pub imported: i32,
    pub skipped: i32,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListNonWorkingDaysQuery {
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkNonWorkingDayItemInput {
    pub date: String,
    pub name: String,
    #[serde(default)]
    pub source_calendar_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkNonWorkingDaysInput {
    pub days: Vec<BulkNonWorkingDayItemInput>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNonWorkingDayInput {
    pub name: String,
}
