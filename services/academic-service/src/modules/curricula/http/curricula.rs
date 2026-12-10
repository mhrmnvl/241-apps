use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListCurriculaQuery;
use crate::modules::curricula::domain::{
    CreateCurriculumInput, CurriculumDetailDto, CurriculumDto, UpdateCurriculumInput,
};
use crate::modules::curricula::use_cases::curricula_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/curricula",
    tag = "Curricula",
    params(ListCurriculaQuery),
    responses(
        (status = 200, body = PaginatedResponse<CurriculumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_curricula(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListCurriculaQuery>,
) -> Result<PaginatedResponse<CurriculumDto>, AppError> {
    assert_permissions(&user, &["curricula.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let res = curricula_uc::list_paged(
        &state.pool,
        query.academic_year_id,
        query.search.as_deref(),
        query.is_active,
        page,
    )
    .await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/curricula/{id}",
    tag = "Curricula",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CurriculumDetailDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_curriculum(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CurriculumDetailDto>, AppError> {
    assert_permissions(&user, &["curricula.read"])?;
    Ok(ApiResponse::ok(
        curricula_uc::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/curricula",
    tag = "Curricula",
    request_body = CreateCurriculumInput,
    responses(
        (status = 201, body = ApiResponse<CurriculumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_curriculum(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateCurriculumInput>,
) -> Result<ApiResponse<CurriculumDto>, AppError> {
    assert_permissions(&user, &["curricula.create"])?;
    Ok(ApiResponse::created(
        curricula_uc::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/curricula/{id}",
    tag = "Curricula",
    params(("id" = Uuid, Path)),
    request_body = UpdateCurriculumInput,
    responses(
        (status = 200, body = ApiResponse<CurriculumDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_curriculum(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCurriculumInput>,
) -> Result<ApiResponse<CurriculumDto>, AppError> {
    assert_permissions(&user, &["curricula.update"])?;
    Ok(ApiResponse::ok(
        curricula_uc::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/curricula/{id}",
    tag = "Curricula",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kurikulum berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_curriculum(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["curricula.delete"])?;
    curricula_uc::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
