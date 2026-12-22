use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    BulkTransferEnrollmentInput, BulkTransferResultDto, DropEnrollmentInput, EnrollmentDto,
    TransferEnrollmentInput,
};
use crate::modules::enrollments::use_cases::{bulk_transfer, drop_student, transfer};
use crate::state::StudentState;

#[utoipa::path(
    patch,
    path = "/student-enrollments/{id}/transfer",
    tag = "Enrollments",
    params(("id" = Uuid, Path)),
    request_body = TransferEnrollmentInput,
    responses(
        (status = 200, body = ApiResponse<EnrollmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_transfer_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Json(input): Json<TransferEnrollmentInput>,
) -> Result<ApiResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.update"])?;
    Ok(ApiResponse::ok(transfer::execute(&state, id, input).await?))
}

#[utoipa::path(
    post,
    path = "/student-enrollments/bulk-transfer",
    tag = "Enrollments",
    request_body = BulkTransferEnrollmentInput,
    responses(
        (status = 201, body = ApiResponse<BulkTransferResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_transfer_enrollments(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<BulkTransferEnrollmentInput>,
) -> Result<ApiResponse<BulkTransferResultDto>, AppError> {
    assert_permissions(&user, &["enrollments.create"])?;
    Ok(ApiResponse::created(
        bulk_transfer::execute(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/student-enrollments/{id}/drop",
    tag = "Enrollments",
    params(("id" = Uuid, Path)),
    request_body = DropEnrollmentInput,
    responses(
        (status = 200, body = ApiResponse<EnrollmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_drop_enrollment(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Json(input): Json<DropEnrollmentInput>,
) -> Result<ApiResponse<EnrollmentDto>, AppError> {
    assert_permissions(&user, &["enrollments.update"])?;
    Ok(ApiResponse::ok(
        drop_student::execute(&state, id, input).await?,
    ))
}
