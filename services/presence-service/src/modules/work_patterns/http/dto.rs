use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::clients::profile_lookup::ProfileSummary;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternDto {
    pub id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub grace_minutes: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternDayDto {
    pub id: Uuid,
    pub work_pattern_id: Uuid,
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternWithDaysDto {
    pub id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub grace_minutes: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub days: Vec<WorkPatternDayDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateWorkPatternInput {
    pub name: String,
    pub grace_minutes: i32,
    #[serde(default)]
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateWorkPatternInput {
    pub name: Option<String>,
    pub grace_minutes: Option<i32>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternDayInput {
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReplaceWorkPatternDaysInput {
    pub days: Vec<WorkPatternDayInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternAssignmentHolderDto {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
}

impl WorkPatternAssignmentHolderDto {
    pub(crate) fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        match profile {
            Some(found) => Self {
                id: user_id,
                username: found.username.clone(),
                display_name: Some(found.name.clone()),
            },
            None => Self {
                id: user_id,
                username: String::new(),
                display_name: None,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WorkPatternAssignmentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub work_pattern_id: Uuid,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub pattern_name: String,
    pub holder: WorkPatternAssignmentHolderDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateWorkPatternAssignmentInput {
    pub user_id: Uuid,
    pub work_pattern_id: Uuid,
    pub effective_from: String,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAssignmentsQuery {
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NonWorkingDayDto {
    pub id: Uuid,
    pub date: Date,
    pub name: String,
    pub source_calendar_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NonWorkingDayImportDto {
    pub imported: i32,
    pub skipped: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HolidayDto {
    pub id: Option<Uuid>,
    pub date: Date,
    pub name: String,
    pub source_calendar_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListNonWorkingDaysQuery {
    pub date_from: Date,
    pub date_to: Date,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkNonWorkingDayItemInput {
    #[schema(format = Date)]
    pub date: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkNonWorkingDaysInput {
    pub days: Vec<BulkNonWorkingDayItemInput>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateNonWorkingDayInput {
    pub name: String,
}
