use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::reference_data::domain::default_true;

pub(crate) const APPROVE_ACTION_ID: Uuid = Uuid::from_u128(1);
pub(crate) const REJECT_ACTION_ID: Uuid = Uuid::from_u128(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ApprovalDecision {
    Approve,
    Reject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ApprovalProcessAction {
    Reject,
    ApproveStep,
    ApproveFinal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ApprovalConsequenceType {
    None,
    FinalApproval,
    Rejection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ApprovalConsequenceStatus {
    NotRequired,
    Pending,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RoleUsageDto {
    pub role_code: String,
    pub steps: i64,
    pub workflows: Vec<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApprovalStepDto {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub step_sequence: i32,
    pub approver_role_code: String,
    pub is_mandatory: bool,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApprovalWorkflowDto {
    pub id: Uuid,
    pub name: String,
    pub target_entity: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub steps: Vec<ApprovalStepDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApprovalLogDto {
    pub id: Uuid,
    pub instance_id: Uuid,
    pub step_sequence: i32,
    pub approver_id: Uuid,
    pub action_id: Uuid,
    pub note: Option<String>,
    pub consequence_type: ApprovalConsequenceType,
    pub consequence_status: ApprovalConsequenceStatus,
    pub consequence_error: Option<String>,
    pub consequence_updated_at: Timestamp,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApprovalConsequenceDto {
    #[serde(rename = "type")]
    pub consequence_type: ApprovalConsequenceType,
    pub status: ApprovalConsequenceStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApprovalProcessResultDto {
    pub success: bool,
    pub action: ApprovalProcessAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_step_sequence: Option<i32>,
    pub log: ApprovalLogDto,
    pub consequence: ApprovalConsequenceDto,
    pub retryable: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalLoanItemAssetDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalLoanItemUnitDto {
    pub id: Uuid,
    pub unit_number: String,
    pub asset: Option<PendingApprovalLoanItemAssetDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalLoanItemDto {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub unit: Option<PendingApprovalLoanItemUnitDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalLoanDetailsDto {
    pub id: Uuid,
    pub loan_number: String,
    pub purpose: String,
    pub expected_return_date: Date,
    pub items: Vec<PendingApprovalLoanItemDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalDto {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub reference_id: Uuid,
    pub status_id: Uuid,
    pub current_step_sequence: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub workflow: Option<ApprovalWorkflowDto>,
    pub logs: Vec<ApprovalLogDto>,
    pub details: Option<PendingApprovalLoanDetailsDto>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateWorkflowStepInput {
    pub step_sequence: i32,
    pub approver_role_code: String,
    #[serde(default = "default_true")]
    pub is_mandatory: bool,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingApprovalsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub role_code: Option<String>,
}
