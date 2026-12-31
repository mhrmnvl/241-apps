use super::dto::ActivateAcademicYearRequest;
use axum::Json;
use axum::extract::{Path, State};
use service_kit::access_control::assert_permissions;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::modules::academic_years::domain::AcademicYearDto;
use crate::modules::academic_years::use_cases::lifecycle;
use crate::state::AcademicState;

#[utoipa::path(
    patch,
    path = "/academic-years/{id}/activate",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    request_body = ActivateAcademicYearRequest,
    responses(
        (status = 200, body = ApiResponse<AcademicYearDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_activate_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ActivateAcademicYearRequest>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.update"])?;
    let changed =
        lifecycle::activate(&state, id, input.semester_id, input.previous_year_id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "academic-years.activate",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::ok(changed))
}

#[utoipa::path(
    patch,
    path = "/academic-years/{id}/deactivate",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AcademicYearDto>),
        (status = 404),
        (status = 503)
    )
)]
pub(crate) async fn handle_deactivate_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.update"])?;
    let changed = lifecycle::deactivate(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "academic-years.deactivate",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::ok(changed))
}
