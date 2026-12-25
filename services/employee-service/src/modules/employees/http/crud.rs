use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{
    CreateEmployeeInput, EmployeeDto, ListEmployeesFilter, UpdateEmployeeInput,
};
use super::super::use_cases;
use super::dto::ListEmployeesQuery;
use crate::state::EmployeeState;

const DEFAULT_LIMIT: i64 = 10;

#[utoipa::path(
    get,
    path = "/employees",
    tag = "Employees",
    params(ListEmployeesQuery),
    responses(
        (status = 200, body = PaginatedResponse<EmployeeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_employees(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<ListEmployeesQuery>,
) -> Result<PaginatedResponse<EmployeeDto>, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: Some(query.limit.unwrap_or(DEFAULT_LIMIT)),
    }
    .validated()?;
    let filter = ListEmployeesFilter::from(query);
    let res = use_cases::list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items
            .into_iter()
            .map(|item| item.for_reader(&user))
            .collect(),
        res.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/employees/{id}",
    tag = "Employees",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<EmployeeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_employee(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<EmployeeDto>, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get::by_id(&state, id).await?.for_reader(&user),
    ))
}

#[utoipa::path(
    post,
    path = "/employees",
    tag = "Employees",
    request_body = CreateEmployeeInput,
    responses(
        (status = 201, body = ApiResponse<EmployeeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_employee(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Json(input): Json<CreateEmployeeInput>,
) -> Result<ApiResponse<EmployeeDto>, AppError> {
    assert_permissions(&user, &["employees.create"])?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, input)
            .await?
            .for_reader(&user),
    ))
}

#[utoipa::path(
    patch,
    path = "/employees/{id}",
    tag = "Employees",
    params(("id" = Uuid, Path)),
    request_body = UpdateEmployeeInput,
    responses(
        (status = 200, body = ApiResponse<EmployeeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_employee(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateEmployeeInput>,
) -> Result<ApiResponse<EmployeeDto>, AppError> {
    assert_permissions(&user, &["employees.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, id, input)
            .await?
            .for_reader(&user),
    ))
}

#[utoipa::path(
    delete,
    path = "/employees/{id}",
    tag = "Employees",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Employee deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_employee(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["employees.delete"])?;
    use_cases::delete::execute(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
