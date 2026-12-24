use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::super::domain::{
    LeaveBalanceRow, LeaveRequestStatus, LeaveTreatment, LeaveTypeRow, LeaveTypeSummary,
};
use crate::clients::profile_lookup::ProfileSummary;
use crate::modules::credentials::PresenceSubjectType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
    pub consumes_quota: bool,
    pub annual_quota: Option<i32>,
    pub requires_document: bool,
    pub applies_to: PresenceSubjectType,
    pub is_active: bool,
}

impl From<LeaveTypeRow> for LeaveTypeDto {
    fn from(row: LeaveTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            treatment: row.treatment,
            consumes_quota: row.consumes_quota,
            annual_quota: row.annual_quota,
            requires_document: row.requires_document,
            applies_to: row.applies_to,
            is_active: row.is_active,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateLeaveTypeInput {
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
    pub consumes_quota: bool,
    #[serde(default)]
    pub annual_quota: Option<i32>,
    pub requires_document: bool,
    pub applies_to: PresenceSubjectType,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLeaveTypeInput {
    pub name: Option<String>,
    pub treatment: Option<LeaveTreatment>,
    pub consumes_quota: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub annual_quota: PatchField<i32>,
    pub requires_document: Option<bool>,
    pub applies_to: Option<PresenceSubjectType>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveActorDto {
    pub id: Uuid,
    pub display_name: Option<String>,
}

impl LeaveActorDto {
    pub(crate) fn from_profile(user_id: Uuid, profile: Option<&ProfileSummary>) -> Self {
        Self {
            id: user_id,
            display_name: profile.map(|p| p.name.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveRequestTypeSummaryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub treatment: LeaveTreatment,
}

impl From<LeaveTypeSummary> for LeaveRequestTypeSummaryDto {
    fn from(summary: LeaveTypeSummary) -> Self {
        Self {
            id: summary.id,
            code: summary.code,
            name: summary.name,
            treatment: summary.treatment,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveRequestDto {
    pub id: Uuid,
    pub requester_id: Uuid,
    pub leave_type_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub reason: String,
    pub document_file_id: Option<Uuid>,
    pub status: LeaveRequestStatus,
    pub approver_id: Option<Uuid>,
    pub decided_at: Option<Timestamp>,
    pub decision_reason: Option<String>,
    pub working_day_count: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub requester: LeaveActorDto,
    pub approver: Option<LeaveActorDto>,
    pub leave_type: LeaveRequestTypeSummaryDto,
    pub days: Vec<Date>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateLeaveRequestInput {
    pub leave_type_id: Uuid,
    #[schema(format = Date)]
    pub start_date: String,
    #[schema(format = Date)]
    pub end_date: String,
    pub reason: String,
    #[serde(default)]
    pub document_file_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RejectLeaveRequestInput {
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateStudentAbsenceInput {
    pub student_user_id: Uuid,
    pub leave_type_id: Uuid,
    #[schema(format = Date)]
    pub start_date: String,
    #[serde(default)]
    #[schema(format = Date)]
    pub end_date: Option<String>,
    pub reason: String,
    #[serde(default)]
    pub document_file_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeaveBalanceDto {
    pub leave_type_id: Uuid,
    pub code: String,
    pub name: String,
    pub year: i32,
    pub quota: i32,
    pub used: i32,
    pub remaining: i32,
}

impl From<LeaveBalanceRow> for LeaveBalanceDto {
    fn from(row: LeaveBalanceRow) -> Self {
        Self {
            leave_type_id: row.leave_type_id,
            code: row.code,
            name: row.name,
            year: row.year,
            quota: row.quota,
            used: row.used,
            remaining: row.remaining,
        }
    }
}
