use axum::extract::{Query, State};
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};

use super::super::use_cases;
use super::dto::{
    BatchScanResultDto, RecordBatchScansInput, RecordScanInput, ScanListItemDto, ScanQuery,
    ScanResultDto,
};
use crate::shared::clock::ClockAnchor;
use crate::shared::device_auth::{
    AuthenticatedDevice, build_clear_device_cookie, build_device_cookie, extract_bearer_token,
};
use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route("/presence/scans/pair", post(handle_pair_device))
        .route("/presence/scans/unpair", post(handle_unpair_device))
        .route("/presence/scans/clock", get(handle_get_clock))
        .route(
            "/presence/scans",
            get(handle_list_scans).post(handle_record_scan),
        )
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new().route("/presence/scans/batch", post(handle_record_batch))
}

#[utoipa::path(
    post,
    path = "/presence/scans/pair",
    tag = "Gate Scans",
    security(("deviceToken" = [])),
    responses(
        (status = 204, description = "Kiosk paired with a device cookie"),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_pair_device(
    _device: AuthenticatedDevice,
    State(state): State<PresenceState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(token) = extract_bearer_token(&headers) {
        let cookie = build_device_cookie(state.cookie_secure, &token)?;
        return Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, cookie)]).into_response());
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}

#[utoipa::path(
    post,
    path = "/presence/scans/unpair",
    tag = "Gate Scans",
    security(()),
    responses(
        (status = 204, description = "Kiosk device cookie removed")
    )
)]
pub(crate) async fn handle_unpair_device(
    State(state): State<PresenceState>,
) -> Result<Response, AppError> {
    let cookie = build_clear_device_cookie(state.cookie_secure)?;
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, cookie)]).into_response())
}

#[utoipa::path(
    get,
    path = "/presence/scans/clock",
    tag = "Gate Scans",
    security(("deviceToken" = [])),
    responses(
        (status = 200, body = ApiResponse<ClockAnchor>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_clock(
    _device: AuthenticatedDevice,
    State(state): State<PresenceState>,
) -> ApiResponse<ClockAnchor> {
    ApiResponse::ok(use_cases::list_clock::get_clock(&state))
}

#[utoipa::path(
    post,
    path = "/presence/scans",
    tag = "Gate Scans",
    request_body = RecordScanInput,
    security(("deviceToken" = [])),
    responses(
        (status = 201, body = ApiResponse<ScanResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_scan(
    device: AuthenticatedDevice,
    State(state): State<PresenceState>,
    Json(input): Json<RecordScanInput>,
) -> Result<ApiResponse<ScanResultDto>, AppError> {
    Ok(ApiResponse::created(
        use_cases::record_scan::execute(&state, device.id, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/presence/scans/batch",
    tag = "Gate Scans",
    request_body = RecordBatchScansInput,
    security(("deviceToken" = [])),
    responses(
        (status = 201, body = ApiResponse<Vec<BatchScanResultDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_record_batch(
    device: AuthenticatedDevice,
    State(state): State<PresenceState>,
    Json(input): Json<RecordBatchScansInput>,
) -> Result<ApiResponse<Vec<BatchScanResultDto>>, AppError> {
    Ok(ApiResponse::created(
        use_cases::record_batch::execute(&state, device.id, input).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/presence/scans",
    tag = "Gate Scans",
    params(ScanQuery),
    responses(
        (status = 200, body = PaginatedResponse<ScanListItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_scans(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ScanQuery>,
) -> Result<PaginatedResponse<ScanListItemDto>, AppError> {
    assert_permissions(&user, &["presence-scans.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let res = use_cases::list_clock::list_scans(&state, query, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}
