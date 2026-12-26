pub(crate) mod domain;
mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::InventoryState;

pub(crate) use domain::{
    ApprovalConsequenceDto, ApprovalConsequenceStatus, ApprovalConsequenceType, ApprovalDecision,
    ApprovalLogDto, ApprovalProcessAction, ApprovalProcessResultDto, ApprovalStepDto,
    ApprovalWorkflowDto, CreateWorkflowStepInput, PendingApprovalDto,
    PendingApprovalLoanDetailsDto, PendingApprovalLoanItemAssetDto, PendingApprovalLoanItemDto,
    PendingApprovalLoanItemUnitDto, RoleUsageDto,
};
pub(crate) use use_cases::cancel_loan_request::execute as cancel_loan_request;
pub(crate) use use_cases::{ApproveActionInput, CreateWorkflowInput};

pub(crate) fn router() -> Router<InventoryState> {
    http::router()
}
