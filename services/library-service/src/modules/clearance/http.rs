use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::clearance::domain::{BorrowerClearance, ClassroomClearanceReport};
use crate::modules::clearance::use_cases::{check_batch, check_borrower, check_classroom};
use crate::state::LibraryState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomClearanceQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchClearanceInput {
    pub user_ids: Vec<Uuid>,
}

pub(super) fn router() -> Router<LibraryState> {
    Router::new()
        .route(
            "/library/clearance/borrowers/{user_id}",
            get(handle_borrower_clearance),
        )
        .route(
            "/library/clearance/classrooms/{classroom_id}",
            get(handle_classroom_clearance),
        )
        .route(
            "/internal/library/clearance/check",
            post(handle_internal_batch_clearance),
        )
}

#[utoipa::path(
    get,
    path = "/library/clearance/borrowers/{userId}",
    tag = "Library Clearance",
    params(("userId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<BorrowerClearance>),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_borrower_clearance(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<BorrowerClearance>, AppError> {
    assert_permissions(&user, &["library-clearance.read"])?;
    Ok(ApiResponse::ok(
        check_borrower(&state.pool, &state.tz, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/library/clearance/classrooms/{classroomId}",
    tag = "Library Clearance",
    params(("classroomId" = Uuid, Path), ClassroomClearanceQuery),
    responses(
        (status = 200, body = ApiResponse<ClassroomClearanceReport>),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_classroom_clearance(
    user: AuthenticatedUser,
    State(state): State<LibraryState>,
    Path(classroom_id): Path<Uuid>,
    Query(query): Query<ClassroomClearanceQuery>,
) -> Result<ApiResponse<ClassroomClearanceReport>, AppError> {
    assert_permissions(&user, &["library-clearance.read"])?;
    let report = check_classroom(
        &state.pool,
        &state.tz,
        state.academic_lookup.as_ref(),
        state.student_lookup.as_ref(),
        state.profile_lookup.as_ref(),
        classroom_id,
        query.semester_id,
    )
    .await?;
    Ok(ApiResponse::ok(report))
}

#[utoipa::path(
    post,
    path = "/internal/library/clearance/check",
    tag = "Library Internal",
    request_body = BatchClearanceInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<BorrowerClearance>>),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_internal_batch_clearance(
    _token: ProvisioningToken,
    State(state): State<LibraryState>,
    Json(input): Json<BatchClearanceInput>,
) -> Result<ApiResponse<Vec<BorrowerClearance>>, AppError> {
    Ok(ApiResponse::ok(
        check_batch(&state.pool, &state.tz, &input.user_ids).await?,
    ))
}
