use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::{CreateSalaryAssignmentInput, SalaryAssignmentDto, use_cases};
use crate::modules::payroll::error::{
    PayrollHttpError, PayrollUnprocessableEnvelope, parse_json_body,
};
use crate::state::HrState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAssignmentsQuery {
    pub user_id: Option<Uuid>,
}

pub(super) fn router() -> Router<HrState> {
    Router::new()
        .route(
            "/payroll/assignments",
            get(handle_list_assignments).post(handle_create_assignment),
        )
        .route(
            "/payroll/assignments/user/{userId}",
            get(handle_list_user_assignments),
        )
        .route(
            "/payroll/assignments/{id}",
            delete(handle_delete_assignment),
        )
}

#[utoipa::path(
    get,
    path = "/payroll/assignments",
    tag = "Payroll Assignments",
    params(ListAssignmentsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<SalaryAssignmentDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_assignments(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Query(query): Query<ListAssignmentsQuery>,
) -> Result<ApiResponse<Vec<SalaryAssignmentDto>>, AppError> {
    assert_permissions(&user, &["payroll-salaries.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state, query.user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/payroll/assignments/user/{userId}",
    tag = "Payroll Assignments",
    params(("userId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<SalaryAssignmentDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_user_assignments(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Path(user_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SalaryAssignmentDto>>, AppError> {
    assert_permissions(&user, &["payroll-salaries.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state, Some(user_id)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/payroll/assignments",
    tag = "Payroll Assignments",
    request_body = CreateSalaryAssignmentInput,
    responses(
        (status = 201, body = ApiResponse<SalaryAssignmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 422, body = PayrollUnprocessableEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_assignment(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    body: Bytes,
) -> Result<ApiResponse<SalaryAssignmentDto>, PayrollHttpError> {
    assert_permissions(&user, &["payroll-salaries.update"])?;
    let actor_id = user.user_uuid()?;
    let input: CreateSalaryAssignmentInput = parse_json_body(&body)?;
    Ok(ApiResponse::created(
        use_cases::create(&state, input, actor_id).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/payroll/assignments/{id}",
    tag = "Payroll Assignments",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SalaryAssignmentDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_assignment(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SalaryAssignmentDto>, AppError> {
    assert_permissions(&user, &["payroll-salaries.update"])?;
    Ok(ApiResponse::ok(use_cases::delete(&state, id).await?))
}
