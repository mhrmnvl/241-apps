pub mod domain;
mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub use domain::{
    APPROVE_ACTION_ID, ApprovalConsequenceDto, ApprovalConsequenceStatus, ApprovalConsequenceType,
    ApprovalDecision, ApprovalLogDto, ApprovalProcessAction, ApprovalProcessResultDto,
    ApprovalStepDto, ApprovalWorkflowDto, CreateWorkflowStepInput, PendingApprovalDto,
    PendingApprovalLoanDetailsDto, PendingApprovalLoanItemAssetDto, PendingApprovalLoanItemDto,
    PendingApprovalLoanItemUnitDto, PendingApprovalsQuery, REJECT_ACTION_ID, RoleUsageDto,
};
pub use use_cases::{ApproveActionInput, CreateWorkflowInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
