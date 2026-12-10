use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::ListAchievementsQuery;
use crate::modules::achievements::domain::{AchievementDto, SaveAchievementInput};
use crate::modules::achievements::use_cases;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/achievements",
    tag = "Achievements",
    params(ListAchievementsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AchievementDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_achievements(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListAchievementsQuery>,
) -> Result<ApiResponse<Vec<AchievementDto>>, AppError> {
    assert_permissions(&user, &["achievements.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state.pool, query.semester_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/achievements",
    tag = "Achievements",
    request_body = SaveAchievementInput,
    responses(
        (status = 204, description = "Prestasi siswa berhasil disimpan"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_achievement(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<SaveAchievementInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["achievements.create"])?;
    use_cases::create(&state.pool, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/achievements/{id}",
    tag = "Achievements",
    params(("id" = Uuid, Path)),
    request_body = SaveAchievementInput,
    responses(
        (status = 204, description = "Prestasi siswa berhasil diperbarui"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_achievement(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SaveAchievementInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["achievements.update"])?;
    use_cases::update(&state.pool, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/achievements/{id}",
    tag = "Achievements",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Prestasi siswa berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_achievement(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["achievements.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
