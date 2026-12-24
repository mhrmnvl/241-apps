use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::academic_years::domain::AcademicYearDto;
use crate::modules::academic_years::use_cases::lifecycle;
use crate::state::AcademicState;

#[utoipa::path(
    patch,
    path = "/academic-years/{id}/activate",
    tag = "Academic Years",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AcademicYearDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_activate_academic_year(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AcademicYearDto>, AppError> {
    assert_permissions(&user, &["academic-years.update"])?;
    let changed = lifecycle::activate(&state, id).await?;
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
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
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
