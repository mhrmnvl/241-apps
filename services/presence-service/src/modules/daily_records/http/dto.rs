use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

pub(crate) use super::super::domain::DailyPresenceDto;
use super::super::domain::{
    CorrectableField, PresenceCorrectionRow, PresenceDayStatus, PresenceValueSource,
};
use crate::clients::profile_lookup::ProfileSummary;
use crate::modules::credentials::PresenceSubjectType;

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
pub(crate) struct DailyPresenceHolderDto {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
}

impl DailyPresenceHolderDto {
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
pub(crate) struct DailyPresenceListItemDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: Date,
    pub check_in_at: Option<Timestamp>,
    pub check_out_at: Option<Timestamp>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub holder: DailyPresenceHolderDto,
    pub corrected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PresenceActorDto {
    pub id: Uuid,
    pub display_name: Option<String>,
}

impl PresenceActorDto {
    pub(crate) fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        Self {
            id: user_id,
            display_name: profile.map(|p| p.name.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PresenceCorrectionDto {
    pub id: Uuid,
    pub daily_presence_id: Uuid,
    pub field: CorrectableField,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
    pub reason: String,
    pub actor_id: Uuid,
    pub created_at: Timestamp,
    pub actor: PresenceActorDto,
}

impl PresenceCorrectionDto {
    pub(crate) fn from_row(row: PresenceCorrectionRow, actor: PresenceActorDto) -> Self {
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
pub(crate) struct DailyPresenceDetailDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: Date,
    pub check_in_at: Option<Timestamp>,
    pub check_out_at: Option<Timestamp>,
    pub check_in_source: Option<PresenceValueSource>,
    pub check_out_source: Option<PresenceValueSource>,
    pub status: PresenceDayStatus,
    pub status_source: PresenceValueSource,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub corrections: Vec<PresenceCorrectionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyDailyPresenceDto {
    pub year: i32,
    pub month: i32,
    pub days: Vec<DailyPresenceDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateDailyPresenceInput {
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    #[schema(format = Date)]
    pub date: String,
    pub status: PresenceDayStatus,
    #[serde(default)]
    pub check_in_at: Option<Timestamp>,
    #[serde(default)]
    pub check_out_at: Option<Timestamp>,
    #[serde(default)]
    pub note: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateDailyPresenceInput {
    #[serde(default)]
    #[schema(value_type = Option<Timestamp>)]
    pub check_in_at: PatchField<Timestamp>,
    #[serde(default)]
    #[schema(value_type = Option<Timestamp>)]
    pub check_out_at: PatchField<Timestamp>,
    #[serde(default)]
    pub status: Option<PresenceDayStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
    pub reason: String,
}
