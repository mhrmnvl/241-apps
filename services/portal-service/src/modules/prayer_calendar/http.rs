use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Router};
use serde::Serialize;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;

use super::domain::{
    HijriMonthDto, PrayerCalendarDto, PrayerDayDto, PrayerMonthDto, PrayerPlaceDto, month_not_found,
};
use super::use_cases::{HijriMonthsOfDay, get_public_calendar, get_public_month};
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_get_prayer_calendar, handle_get_prayer_month),
    components(schemas(
        PrayerCalendarDto,
        HijriMonthDto,
        PrayerPlaceDto,
        PrayerDayDto,
        PrayerMonthDto
    ))
)]
pub(crate) struct PrayerCalendarApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/public/prayer-calendar",
            get(handle_get_prayer_calendar).layer(Extension(HijriMonthsOfDay::default())),
        )
        .route(
            "/portal/public/prayer-calendar/{year}/{month}",
            get(handle_get_prayer_month),
        )
}

#[utoipa::path(
    get,
    path = "/portal/public/prayer-calendar",
    tag = "Portal Public Prayer Calendar",
    security(()),
    responses(
        (status = 200, body = ApiResponse<PrayerCalendarDto>),
        (status = 503)
    )
)]
async fn handle_get_prayer_calendar(
    State(state): State<PortalState>,
    Extension(months_of_day): Extension<HijriMonthsOfDay>,
) -> Result<Response, AppError> {
    let calendar = get_public_calendar(&state, &months_of_day).await?;
    Ok(cached(calendar))
}

#[utoipa::path(
    get,
    path = "/portal/public/prayer-calendar/{year}/{month}",
    tag = "Portal Public Prayer Calendar",
    params(("year" = i32, Path), ("month" = i32, Path)),
    security(()),
    responses(
        (status = 200, body = ApiResponse<PrayerMonthDto>),
        (status = 404),
        (status = 503)
    )
)]
async fn handle_get_prayer_month(
    State(state): State<PortalState>,
    path: Result<Path<(i16, i8)>, PathRejection>,
) -> Result<Response, AppError> {
    let Path((year, month)) = path.map_err(|_| month_not_found())?;
    Ok(cached(get_public_month(&state, year, month).await?))
}

fn cached<T: Serialize>(data: T) -> Response {
    (
        [(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60"),
        )],
        ApiResponse::ok(data),
    )
        .into_response()
}
