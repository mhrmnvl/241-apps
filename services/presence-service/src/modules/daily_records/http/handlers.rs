use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::super::domain::{PresenceRecapDto, PresenceRecapExportRowDto};
use super::super::use_cases::{self, list::ListDailyRecordsFilter, recap::RecapFilter};
use super::dto::{
    CreateDailyPresenceInput, DailyPresenceDetailDto, DailyPresenceDto, DailyPresenceListItemDto,
    ListDailyRecordsQuery, MyDailyPresenceDto, MyDailyRecordsQuery, RecapQuery,
    UpdateDailyPresenceInput,
};
use crate::state::PresenceState;

const DAILY_RECORDS_DEFAULT_LIMIT: i64 = 50;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route("/presence/daily-records", post(handle_create_daily_record))
        .route(
            "/presence/daily-records/me",
            get(handle_get_my_daily_records),
        )
        .route(
            "/presence/daily-records/{id}",
            get(handle_get_daily_record).patch(handle_update_daily_record),
        )
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new()
        .route("/presence/daily-records", get(handle_list_daily_records))
        .route("/presence/daily-records/recap", get(handle_get_recap))
        .route(
            "/presence/daily-records/recap/export",
            get(handle_export_recap),
        )
}

#[utoipa::path(
    get, path = "/presence/daily-records", tag = "Daily Records", params(ListDailyRecordsQuery),
    responses(
        (status = 200, body = PaginatedResponse<DailyPresenceListItemDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_daily_records(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListDailyRecordsQuery>,
) -> Result<PaginatedResponse<DailyPresenceListItemDto>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: Some(query.limit.unwrap_or(DAILY_RECORDS_DEFAULT_LIMIT)),
    }
    .normalize();
    let filter = ListDailyRecordsFilter {
        date: query.date,
        subject_type: query.subject_type,
        user_id: query.user_id,
        status: query.status,
    };
    let res = use_cases::list::execute(&state, filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get, path = "/presence/daily-records/me", tag = "Daily Records", params(MyDailyRecordsQuery),
    responses(
        (status = 200, body = ApiResponse<MyDailyPresenceDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_daily_records(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<MyDailyRecordsQuery>,
) -> Result<ApiResponse<MyDailyPresenceDto>, AppError> {
    assert_permissions(&user, &["presence-records.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::mine::execute(&state, user_id, query.year, query.month).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/daily-records/recap", tag = "Daily Records", params(RecapQuery),
    responses(
        (status = 200, body = ApiResponse<PresenceRecapDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_recap(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<RecapQuery>,
) -> Result<ApiResponse<PresenceRecapDto>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    let filter = RecapFilter {
        year: query.year,
        month: query.month,
        subject_type: query.subject_type,
        user_id: query.user_id,
    };
    Ok(ApiResponse::ok(
        use_cases::recap::execute(&state, filter).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/daily-records/recap/export", tag = "Daily Records", params(RecapQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<PresenceRecapExportRowDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_recap(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<RecapQuery>,
) -> Result<ApiResponse<Vec<PresenceRecapExportRowDto>>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    let filter = RecapFilter {
        year: query.year,
        month: query.month,
        subject_type: query.subject_type,
        user_id: query.user_id,
    };
    Ok(ApiResponse::ok(
        use_cases::recap::export(&state, filter).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/daily-records/{id}", tag = "Daily Records", params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<DailyPresenceDetailDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_daily_record(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<DailyPresenceDetailDto>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    Ok(ApiResponse::ok(
        use_cases::detail::execute(&state, id).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/daily-records", tag = "Daily Records", request_body = CreateDailyPresenceInput,
    responses(
        (status = 201, body = ApiResponse<DailyPresenceDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_daily_record(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateDailyPresenceInput>,
) -> Result<ApiResponse<DailyPresenceDto>, AppError> {
    assert_permissions(&user, &["presence-records.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    patch, path = "/presence/daily-records/{id}", tag = "Daily Records",
    params(("id" = Uuid, Path)), request_body = UpdateDailyPresenceInput,
    responses(
        (status = 200, body = ApiResponse<DailyPresenceDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_daily_record(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateDailyPresenceInput>,
) -> Result<ApiResponse<DailyPresenceDto>, AppError> {
    assert_permissions(&user, &["presence-records.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, actor_id, id, input).await?,
    ))
}
