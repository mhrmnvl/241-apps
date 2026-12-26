use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::IntoParams;
use uuid::Uuid;

use super::domain::{
    CreateEmployeePositionInput, EmployeePositionDto, UpdateEmployeePositionInput,
};
use super::use_cases;
use crate::state::EmployeeState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeIdQuery {
    pub employee_id: Uuid,
}

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route(
            "/employee-positions",
            get(handle_list_employee_positions).post(handle_assign_employee_position),
        )
        .route(
            "/employee-positions/{id}",
            patch(handle_update_employee_position).delete(handle_remove_employee_position),
        )
}

#[utoipa::path(
    get,
    path = "/employee-positions",
    tag = "Employee Positions",
    params(EmployeeIdQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeePositionDto>>),
        (status = 404)
    )
)]
pub(crate) async fn handle_list_employee_positions(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<EmployeeIdQuery>,
) -> Result<ApiResponse<Vec<EmployeePositionDto>>, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state.pool, query.employee_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/employee-positions",
    tag = "Employee Positions",
    params(EmployeeIdQuery),
    request_body = CreateEmployeePositionInput,
    responses(
        (status = 201, body = ApiResponse<EmployeePositionDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_assign_employee_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<EmployeeIdQuery>,
    Json(input): Json<CreateEmployeePositionInput>,
) -> Result<ApiResponse<EmployeePositionDto>, AppError> {
    assert_permissions(&user, &["employees.create"])?;
    if input.replaces_id.is_some() {
        assert_permissions(&user, &["employees.delete"])?;
    }
    Ok(ApiResponse::created(
        use_cases::assign(&state.pool, query.employee_id, &input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/employee-positions/{id}",
    tag = "Employee Positions",
    params(
        ("id" = Uuid, Path),
        EmployeeIdQuery
    ),
    request_body = UpdateEmployeePositionInput,
    responses(
        (status = 200, body = ApiResponse<EmployeePositionDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_update_employee_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Query(query): Query<EmployeeIdQuery>,
    Json(input): Json<UpdateEmployeePositionInput>,
) -> Result<ApiResponse<EmployeePositionDto>, AppError> {
    assert_permissions(&user, &["employees.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, query.employee_id, id, &input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/employee-positions/{id}",
    tag = "Employee Positions",
    params(
        ("id" = Uuid, Path),
        EmployeeIdQuery
    ),
    responses(
        (status = 204, description = "Position assignment deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_remove_employee_position(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Query(query): Query<EmployeeIdQuery>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["employees.delete"])?;
    use_cases::remove(&state.pool, query.employee_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
