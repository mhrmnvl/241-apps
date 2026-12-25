use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use platform_core::response::ApiResponse;

use super::super::domain::PublicSchoolProfileDto;
use super::super::use_cases::reads;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/school-profile",
    tag = "Portal Public School Profile",
    security(()),
    responses(
        (status = 200, body = ApiResponse<PublicSchoolProfileDto>)
    )
)]
pub(crate) async fn handle_get_public_profile(
    State(state): State<PortalState>,
) -> Result<Response, AppError> {
    let dto = reads::get_public_profile(&state).await?;
    Ok((
        [(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60, stale-while-revalidate=300"),
        )],
        ApiResponse::ok(dto),
    )
        .into_response())
}
