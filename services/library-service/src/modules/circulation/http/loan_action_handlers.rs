use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::profiles::with_actor_names;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::circulation::domain::{BookLoan, LoanSettlement};
use crate::modules::circulation::use_cases::borrow_copy::{BorrowCopyInput, borrow_copy};
use crate::modules::circulation::use_cases::mark_lost::{MarkLostInput, mark_loan_lost};
use crate::modules::circulation::use_cases::renew_loan::renew_loan;
use crate::modules::circulation::use_cases::return_loan::{
    ReturnByCodeInput, ReturnLoanInput, return_by_code, return_loan,
};
use crate::state::LibraryState;

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route("/library/loans", post(handle_borrow))
        .route("/library/loans/return-by-code", post(handle_return_by_code))
        .route("/library/loans/{id}/return", post(handle_return))
        .route("/library/loans/{id}/renew", post(handle_renew))
        .route("/library/loans/{id}/mark-lost", post(handle_mark_lost))
}

#[utoipa::path(
    post,
    path = "/library/loans",
    tag = "Library Circulation",
    request_body = BorrowCopyInput,
    responses((status = 201, body = ApiResponse<BookLoan>))
)]
pub(crate) async fn handle_borrow(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Json(input): Json<BorrowCopyInput>,
) -> Result<ApiResponse<BookLoan>, AppError> {
    assert_permissions(&user, &["library-loans.manage"])?;
    let actor = user.user_uuid()?;
    let loan = borrow_copy(
        &state.pool,
        state.student_lookup.as_ref(),
        state.employee_lookup.as_ref(),
        &state.tz,
        actor,
        input,
    )
    .await?;
    write_loan_audit(&state, user.user_id, "library.loan.created", loan.id).await;
    Ok(with_actor_names(&state, ApiResponse::created(loan)).await)
}

#[utoipa::path(
    post,
    path = "/library/loans/{id}/return",
    tag = "Library Circulation",
    params(("id" = Uuid, Path)),
    request_body = ReturnLoanInput,
    responses((status = 200, body = ApiResponse<LoanSettlement>))
)]
pub(crate) async fn handle_return(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReturnLoanInput>,
) -> Result<ApiResponse<LoanSettlement>, AppError> {
    assert_permissions(&user, &["library-loans.manage"])?;
    let actor = user.user_uuid()?;
    let settled = return_loan(&state.pool, &state.tz, id, actor, input).await?;
    write_loan_audit(
        &state,
        user.user_id,
        "library.loan.returned",
        settled.loan.id,
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(settled)).await)
}

#[utoipa::path(
    post,
    path = "/library/loans/return-by-code",
    tag = "Library Circulation",
    request_body = ReturnByCodeInput,
    responses((status = 200, body = ApiResponse<LoanSettlement>))
)]
pub(crate) async fn handle_return_by_code(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Json(input): Json<ReturnByCodeInput>,
) -> Result<ApiResponse<LoanSettlement>, AppError> {
    assert_permissions(&user, &["library-loans.manage"])?;
    let actor = user.user_uuid()?;
    let settled = return_by_code(
        &state.pool,
        &state.tz,
        &input.copy_code,
        actor,
        ReturnLoanInput {
            return_condition: input.return_condition,
            damage_fee_rupiah: input.damage_fee_rupiah,
            notes: input.notes,
        },
    )
    .await?;
    write_loan_audit(
        &state,
        user.user_id,
        "library.loan.returned",
        settled.loan.id,
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(settled)).await)
}

#[utoipa::path(
    post,
    path = "/library/loans/{id}/renew",
    tag = "Library Circulation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ApiResponse<BookLoan>))
)]
pub(crate) async fn handle_renew(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BookLoan>, AppError> {
    assert_permissions(&user, &["library-loans.manage"])?;
    let loan = renew_loan(&state.pool, &state.tz, id).await?;
    write_loan_audit(&state, user.user_id, "library.loan.renewed", loan.id).await;
    Ok(with_actor_names(&state, ApiResponse::ok(loan)).await)
}

#[utoipa::path(
    post,
    path = "/library/loans/{id}/mark-lost",
    tag = "Library Circulation",
    params(("id" = Uuid, Path)),
    request_body = MarkLostInput,
    responses((status = 200, body = ApiResponse<LoanSettlement>))
)]
pub(crate) async fn handle_mark_lost(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(id): Path<Uuid>,
    Json(input): Json<MarkLostInput>,
) -> Result<ApiResponse<LoanSettlement>, AppError> {
    assert_permissions(&user, &["library-loans.manage"])?;
    let actor = user.user_uuid()?;
    let settled = mark_loan_lost(&state.pool, &state.tz, id, actor, input).await?;
    write_loan_audit(
        &state,
        user.user_id,
        "library.loan.marked_lost",
        settled.loan.id,
    )
    .await;
    Ok(with_actor_names(&state, ApiResponse::ok(settled)).await)
}

async fn write_loan_audit(state: &LibraryState, user_id: String, action: &str, loan_id: Uuid) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(user_id),
            action: action.to_owned(),
            resource: "book_loan".to_owned(),
            resource_id: Some(loan_id.to_string()),
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
