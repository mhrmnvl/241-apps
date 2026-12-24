use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, CreateBloodTypeDto, CreateReligionDto, ReferenceListQuery,
    ReligionResponseDto, UpdateBloodTypeDto, UpdateReligionDto,
};
use crate::modules::reference_data::use_cases::{
    list_blood_types, list_religions, manage_blood_types, manage_religions,
};
use crate::state::IdentityState;

#[utoipa::path(
    get, path = "/religions", operation_id = "list_religions", tag = "Religions",
    security(("bearer_auth" = [])), params(ReferenceListQuery),
    responses((status = 200, body = PaginatedResponse<ReligionResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_get_religions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ReferenceListQuery>,
) -> Result<PaginatedResponse<ReligionResponseDto>, AppError> {
    assert_permissions(&user, &["religions.read"])?;
    let page = query.pagination().validated()?;
    let (items, total) = list_religions::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(items, total, page.page, page.limit))
}

#[utoipa::path(
    post, path = "/religions", operation_id = "create_religion", tag = "Religions",
    security(("bearer_auth" = [])), request_body = CreateReligionDto,
    responses((status = 201, body = ApiResponse<ReligionResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_religion(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateReligionDto>,
) -> Result<ApiResponse<ReligionResponseDto>, AppError> {
    assert_permissions(&user, &["religions.create"])?;
    Ok(ApiResponse::created(
        manage_religions::create(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    get, path = "/religions/{id}", operation_id = "get_religion", tag = "Religions",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Religion UUID")),
    responses((status = 200, body = ApiResponse<ReligionResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_religion(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ReligionResponseDto>, AppError> {
    assert_permissions(&user, &["religions.read"])?;
    Ok(ApiResponse::ok(
        manage_religions::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    patch, path = "/religions/{id}", operation_id = "update_religion", tag = "Religions",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Religion UUID")),
    request_body = UpdateReligionDto,
    responses((status = 200, body = ApiResponse<ReligionResponseDto>), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_update_religion(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateReligionDto>,
) -> Result<ApiResponse<ReligionResponseDto>, AppError> {
    assert_permissions(&user, &["religions.update"])?;
    Ok(ApiResponse::ok(
        manage_religions::update(&state.pool, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete, path = "/religions/{id}", operation_id = "delete_religion", tag = "Religions",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Religion UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_delete_religion(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["religions.delete"])?;
    manage_religions::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get, path = "/blood-types", operation_id = "list_blood_types", tag = "Blood Types",
    security(("bearer_auth" = [])), params(ReferenceListQuery),
    responses((status = 200, body = PaginatedResponse<BloodTypeResponseDto>), (status = 401), (status = 403))
)]
pub async fn handle_get_blood_types(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ReferenceListQuery>,
) -> Result<PaginatedResponse<BloodTypeResponseDto>, AppError> {
    assert_permissions(&user, &["blood-types.read"])?;
    let page = query.pagination().validated()?;
    let (items, total) = list_blood_types::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(items, total, page.page, page.limit))
}

#[utoipa::path(
    post, path = "/blood-types", operation_id = "create_blood_type", tag = "Blood Types",
    security(("bearer_auth" = [])), request_body = CreateBloodTypeDto,
    responses((status = 201, body = ApiResponse<BloodTypeResponseDto>), (status = 401), (status = 403), (status = 409))
)]
pub async fn handle_create_blood_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Json(dto): Json<CreateBloodTypeDto>,
) -> Result<ApiResponse<BloodTypeResponseDto>, AppError> {
    assert_permissions(&user, &["blood-types.create"])?;
    Ok(ApiResponse::created(
        manage_blood_types::create(&state.pool, &dto).await?,
    ))
}

#[utoipa::path(
    get, path = "/blood-types/{id}", operation_id = "get_blood_type", tag = "Blood Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Blood type UUID")),
    responses((status = 200, body = ApiResponse<BloodTypeResponseDto>), (status = 401), (status = 403), (status = 404))
)]
pub async fn handle_get_blood_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BloodTypeResponseDto>, AppError> {
    assert_permissions(&user, &["blood-types.read"])?;
    Ok(ApiResponse::ok(
        manage_blood_types::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    patch, path = "/blood-types/{id}", operation_id = "update_blood_type", tag = "Blood Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Blood type UUID")),
    request_body = UpdateBloodTypeDto,
    responses((status = 200, body = ApiResponse<BloodTypeResponseDto>), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_update_blood_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateBloodTypeDto>,
) -> Result<ApiResponse<BloodTypeResponseDto>, AppError> {
    assert_permissions(&user, &["blood-types.update"])?;
    Ok(ApiResponse::ok(
        manage_blood_types::update(&state.pool, id, &dto).await?,
    ))
}

#[utoipa::path(
    delete, path = "/blood-types/{id}", operation_id = "delete_blood_type", tag = "Blood Types",
    security(("bearer_auth" = [])), params(("id" = Uuid, Path, description = "Blood type UUID")),
    responses((status = 204), (status = 401), (status = 403), (status = 404), (status = 409))
)]
pub async fn handle_delete_blood_type(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["blood-types.delete"])?;
    manage_blood_types::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
