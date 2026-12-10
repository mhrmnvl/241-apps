use chrono::{DateTime, NaiveDate, Utc};
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub use super::super::domain::DailyPresenceDto;
use super::super::domain::{
    CorrectableField, PresenceCorrectionRow, PresenceDayStatus, PresenceValueSource,
};
use crate::modules::credentials::PresenceSubjectType;
use crate::platform::profile_lookup::ProfileSummary;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListDailyRecordsQuery {
    #[param(required = true)]
    pub date: Option<String>,
    pub subject_type: Option<PresenceSubjectType>,
    pub user_id: Option<Uuid>,
    pub status: Option<PresenceDayStatus>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyDailyRecordsQuery {
    pub year: Option<i32>,
    pub month: Option<i32>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecapQuery {
    #[param(required = true)]
    pub year: Option<i32>,
    #[param(required = true)]
    pub month: Option<i32>,
    pub subject_type: Option<PresenceSubjectType>,
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DailyPresenceHolderDto {
    pub id: Uuid,
    pub identifier: String,
    pub display_name: Option<String>,
}

impl DailyPresenceHolderDto {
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
pub struct DailyPresenceListItemDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: NaiveDate,
    pub check_in_at: Option<DateTime<Utc>>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub holder: DailyPresenceHolderDto,
    pub corrected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresenceActorDto {
    pub id: Uuid,
    pub display_name: Option<String>,
}

impl PresenceActorDto {
    pub fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        Self {
            id: user_id,
            display_name: profile.map(|p| p.name.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresenceCorrectionDto {
    pub id: Uuid,
    pub daily_presence_id: Uuid,
    pub field: CorrectableField,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
    pub reason: String,
    pub actor_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub actor: PresenceActorDto,
}

impl PresenceCorrectionDto {
    pub fn from_row(row: PresenceCorrectionRow, actor: PresenceActorDto) -> Self {
        Self {
            id: row.id,
            daily_presence_id: row.daily_presence_id,
            field: row.field,
            previous_value: row.previous_value,
            new_value: row.new_value,
            reason: row.reason,
            actor_id: row.actor_id,
            created_at: row.created_at,
            actor,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DailyPresenceDetailDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: NaiveDate,
    pub check_in_at: Option<DateTime<Utc>>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub corrections: Vec<PresenceCorrectionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyDailyPresenceDto {
    pub year: i32,
    pub month: i32,
    pub days: Vec<DailyPresenceDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDailyPresenceInput {
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: String,
    pub status: PresenceDayStatus,
    #[serde(default)]
    pub check_in_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub check_out_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub note: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDailyPresenceInput {
    #[serde(default)]
    #[schema(value_type = Option<DateTime<Utc>>)]
    pub check_in_at: PatchField<DateTime<Utc>>,
    #[serde(default)]
    #[schema(value_type = Option<DateTime<Utc>>)]
    pub check_out_at: PatchField<DateTime<Utc>>,
    #[serde(default)]
    pub status: Option<PresenceDayStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
    pub reason: String,
}
