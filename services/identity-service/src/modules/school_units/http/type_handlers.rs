use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::school_units::sub_domain::{
    CreateSchoolUnitTypeDto, SchoolUnitTypeItemResponseDto, UpdateSchoolUnitTypeDto,
};
use crate::modules::school_units::use_cases::manage_unit_types;
use crate::state::IdentityState;

#[utoipa::path(
    get, path = "/school-unit-types", operation_id = "list_school_unit_types", tag = "School Unit Types",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<SchoolUnitTypeItemResponseDto>>), (status = 401), (status = 403))
)]
pub async fn handle_list_types(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<SchoolUnitTypeItemResponseDto>>, AppError> {
    assert_permissions(&user, &["school-units.read"])?;
    Ok(ApiResponse::ok(manage_unit_types::list(&state.pool).await?))
}

#[utoipa::path(
    post, path = "/school-unit-types", operation_id = "create_school_unit_type", tag = "School Unit Types",
    security(("bearer_auth" = [])), request_body = CreateSchoolUnitTypeDto,
    responses((status = 201, body = ApiResponse<SchoolUnitTypeItemResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateSchoolUnitTypeDto>,
) -> Result<ApiResponse<SchoolUnitTypeItemResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.create"])?;
    Ok(ApiResponse::created(
        manage_unit_types::create(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    get, path = "/school-unit-types/{id}", operation_id = "get_school_unit_type", tag = "School Unit Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "School unit type UUID")),
    responses((status = 200, body = ApiResponse<SchoolUnitTypeItemResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SchoolUnitTypeItemResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.read"])?;
    Ok(ApiResponse::ok(
        manage_unit_types::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    patch, path = "/school-unit-types/{id}", operation_id = "update_school_unit_type", tag = "School Unit Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "School unit type UUID")),
    request_body = UpdateSchoolUnitTypeDto,
    responses((status = 200, body = ApiResponse<SchoolUnitTypeItemResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_update_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateSchoolUnitTypeDto>,
) -> Result<ApiResponse<SchoolUnitTypeItemResponseDto>, AppError> {
    assert_permissions(&user, &["school-units.update"])?;
    Ok(ApiResponse::ok(
        manage_unit_types::update(&state.pool, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete, path = "/school-unit-types/{id}", operation_id = "delete_school_unit_type", tag = "School Unit Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "School unit type UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_delete_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["school-units.update"])?;
    manage_unit_types::remove(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
