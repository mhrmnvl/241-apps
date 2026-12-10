use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::waves::dto::{
    CreateWaveRequest, ListWavesQuery, UpdateWaveRequest, WaveDto, WaveSummaryDto,
};
use crate::modules::waves::use_cases;
use crate::shared::response::{PageMeta, QueueResponse};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/waves",
    tag = "Admission — Waves",
    params(ListWavesQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<WaveSummaryDto, PageMeta>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_waves(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<ListWavesQuery>,
) -> Result<QueueResponse<WaveSummaryDto, PageMeta>, AppError> {
    assert_permissions(&user, &["admission-waves.read"])?;
    use_cases::list::execute(&state, query).await
}

#[utoipa::path(
    get,
    path = "/admissions/waves/{id}",
    tag = "Admission — Waves",
    params(("id" = Uuid, Path, description = "Wave ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<WaveDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_wave(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<WaveDto>, AppError> {
    assert_permissions(&user, &["admission-waves.read"])?;
    Ok(ApiResponse::ok(use_cases::get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/waves",
    tag = "Admission — Waves",
    request_body = CreateWaveRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<WaveDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_wave(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<CreateWaveRequest>,
) -> Result<ApiResponse<WaveDto>, AppError> {
    assert_permissions(&user, &["admission-waves.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/waves/{id}",
    tag = "Admission — Waves",
    params(("id" = Uuid, Path, description = "Wave ID")),
    request_body = UpdateWaveRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<WaveDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_wave(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateWaveRequest>,
) -> Result<ApiResponse<WaveDto>, AppError> {
    assert_permissions(&user, &["admission-waves.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, actor_id, id, body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/admissions/waves/{id}",
    tag = "Admission — Waves",
    params(("id" = Uuid, Path, description = "Wave ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Wave deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_wave(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["admission-waves.delete"])?;
    let actor_id = user.user_uuid()?;
    use_cases::delete::execute(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
