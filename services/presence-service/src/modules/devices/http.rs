use axum::extract::{Path, Query, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::domain::{
    CreateDeviceInput, DeviceDto, DeviceWithTokenDto, ListDevicesFilter, UpdateDeviceInput,
};
use super::use_cases;
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListDevicesQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub is_active: Option<bool>,
    pub search: Option<String>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/devices",
            get(handle_list_devices).post(handle_register_device),
        )
        .route(
            "/presence/devices/{id}/rotate-token",
            post(handle_rotate_device_token),
        )
        .route(
            "/presence/devices/{id}",
            patch(handle_update_device).delete(handle_delete_device),
        )
}

#[utoipa::path(
    get,
    path = "/presence/devices",
    tag = "Gate Devices",
    params(ListDevicesQuery),
    responses(
        (status = 200, body = PaginatedResponse<DeviceDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_devices(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListDevicesQuery>,
) -> Result<PaginatedResponse<DeviceDto>, AppError> {
    assert_permissions(&user, &["presence-devices.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListDevicesFilter {
        is_active: query.is_active,
        search: query.search,
    };
    let res = use_cases::list(&state.pool, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    post,
    path = "/presence/devices",
    tag = "Gate Devices",
    request_body = CreateDeviceInput,
    responses(
        (status = 201, body = ApiResponse<DeviceWithTokenDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_register_device(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateDeviceInput>,
) -> Result<ApiResponse<DeviceWithTokenDto>, AppError> {
    assert_permissions(&user, &["presence-devices.create"])?;
    Ok(ApiResponse::created(
        use_cases::register(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/presence/devices/{id}/rotate-token",
    tag = "Gate Devices",
    params(("id" = Uuid, Path)),
    responses(
        (status = 201, body = ApiResponse<DeviceWithTokenDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rotate_device_token(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<DeviceWithTokenDto>, AppError> {
    assert_permissions(&user, &["presence-devices.update"])?;
    Ok(ApiResponse::created(
        use_cases::rotate_token(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/presence/devices/{id}",
    tag = "Gate Devices",
    params(("id" = Uuid, Path)),
    request_body = UpdateDeviceInput,
    responses(
        (status = 200, body = ApiResponse<DeviceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_device(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDeviceInput>,
) -> Result<ApiResponse<DeviceDto>, AppError> {
    assert_permissions(&user, &["presence-devices.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/presence/devices/{id}",
    tag = "Gate Devices",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<DeviceDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_device(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<DeviceDto>, AppError> {
    assert_permissions(&user, &["presence-devices.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::soft_delete(&state.pool, id).await?,
    ))
}
