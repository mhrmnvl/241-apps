use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::super::domain::{ScanDirection, ScanOutcome, ScanReplayRow, ScanWithDeviceRow};
use crate::clients::profile_lookup::ProfileSummary;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::daily_records::{DailyPresenceRow, PresenceDayStatus};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordScanInput {
    pub code: String,
    pub client_event_id: Uuid,
    #[serde(default)]
    pub occurred_at: Option<Timestamp>,
    #[serde(default)]
    pub clock_anchor_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordBatchScansInput {
    pub scans: Vec<RecordScanInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanPersonDto {
    pub display_name: Option<String>,
    pub subject_type: PresenceSubjectType,
    pub photo_url: Option<String>,
}

impl ScanPersonDto {
    pub(crate) fn from_profile(
        subject_type: PresenceSubjectType,
        profile: &ProfileSummary,
    ) -> Self {
        Self {
            display_name: Some(profile.name.clone()),
            subject_type,
            photo_url: profile
                .avatar_storage_key
                .as_deref()
                .filter(|k| !k.is_empty())
                .map(|k| format!("/files/{k}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanResultDto {
    pub outcome: ScanOutcome,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<ScanPersonDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leave_conflict: Option<bool>,
    pub direction: ScanDirection,
    pub day_status: PresenceDayStatus,
    pub late_minutes: i32,
    pub recorded_at: Timestamp,
}

impl ScanResultDto {
    pub(crate) fn replay(row: &ScanReplayRow) -> Self {
        Self {
            outcome: row.outcome,
            person: None,
            rejection_reason: None,
            leave_conflict: None,
            direction: ScanDirection::None,
            day_status: PresenceDayStatus::NotExpected,
            late_minutes: 0,
            recorded_at: row.occurred_at,
        }
    }

    pub(crate) fn rejected(outcome: ScanOutcome, reason: String, recorded_at: Timestamp) -> Self {
        Self {
            outcome,
            person: None,
            rejection_reason: Some(reason),
            leave_conflict: None,
            direction: ScanDirection::None,
            day_status: PresenceDayStatus::NotExpected,
            late_minutes: 0,
            recorded_at,
        }
    }

    pub(crate) fn duplicate(person: ScanPersonDto, recorded_at: Timestamp) -> Self {
        Self {
            outcome: ScanOutcome::Duplicate,
            person: Some(person),
            rejection_reason: None,
            leave_conflict: None,
            direction: ScanDirection::None,
            day_status: PresenceDayStatus::Present,
            late_minutes: 0,
            recorded_at,
        }
    }

    pub(crate) fn accepted_check_in(
        person: ScanPersonDto,
        row: &DailyPresenceRow,
        leave_conflict: bool,
        recorded_at: Timestamp,
    ) -> Self {
        Self {
            outcome: ScanOutcome::Accepted,
            person: Some(person),
            rejection_reason: None,
            leave_conflict: leave_conflict.then_some(true),
            direction: ScanDirection::CheckIn,
            day_status: row.status,
            late_minutes: row.late_minutes,
            recorded_at,
        }
    }

    pub(crate) fn accepted_check_out(
        person: ScanPersonDto,
        row: &DailyPresenceRow,
        recorded_at: Timestamp,
    ) -> Self {
        Self {
            outcome: ScanOutcome::Accepted,
            person: Some(person),
            rejection_reason: None,
            leave_conflict: None,
            direction: ScanDirection::CheckOut,
            day_status: row.status,
            late_minutes: row.late_minutes,
            recorded_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchScanResultDto {
    pub client_event_id: Uuid,
    pub outcome: ScanOutcome,
    pub accepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanDeviceDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanListItemDto {
    pub id: Uuid,
    pub device_id: Uuid,
    pub credential_id: Option<Uuid>,
    pub presented_code: String,
    pub client_event_id: Uuid,
    pub occurred_at: Timestamp,
    pub received_at: Timestamp,
    pub outcome: ScanOutcome,
    pub rejection_reason: Option<String>,
    pub device: ScanDeviceDto,
}

impl From<ScanWithDeviceRow> for ScanListItemDto {
    fn from(row: ScanWithDeviceRow) -> Self {
        Self {
            id: row.id,
            device_id: row.device_id,
            credential_id: row.credential_id,
            presented_code: row.presented_code,
            client_event_id: row.client_event_id,
            occurred_at: row.occurred_at,
            received_at: row.received_at,
            outcome: row.outcome,
            rejection_reason: row.rejection_reason,
            device: ScanDeviceDto {
                id: row.device_id,
                name: row.device_name,
            },
        }
    }
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub device_id: Option<Uuid>,
    pub credential_id: Option<Uuid>,
    pub outcome: Option<ScanOutcome>,
    pub from_date: Option<String>,
    pub to_date: Option<String>,
}
