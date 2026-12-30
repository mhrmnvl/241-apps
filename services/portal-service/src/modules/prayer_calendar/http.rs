use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Extension, Router};
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;

use super::domain::{HijriMonthDto, PrayerCalendarDto, PrayerDayDto, PrayerPlaceDto};
use super::use_cases::{HijriMonthsOfDay, get_public_calendar};
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_get_prayer_calendar),
    components(schemas(PrayerCalendarDto, HijriMonthDto, PrayerPlaceDto, PrayerDayDto))
)]
pub(crate) struct PrayerCalendarApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new().route(
        "/portal/public/prayer-calendar",
        get(handle_get_prayer_calendar).layer(Extension(HijriMonthsOfDay::default())),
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
    Ok((
        [(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60"),
        )],
        ApiResponse::ok(calendar),
    )
        .into_response())
}
