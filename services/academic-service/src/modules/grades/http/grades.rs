use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListGradesQuery;
use crate::modules::grades::domain::{CreateGradeInput, GradeDto, UpdateGradeInput};
use crate::modules::grades::use_cases::grades_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/grades",
    tag = "Grades",
    params(ListGradesQuery),
    responses(
        (status = 200, body = PaginatedResponse<GradeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grades(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListGradesQuery>,
) -> Result<PaginatedResponse<GradeDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let res =
        grades_uc::list_paged(&state.pool, query.search.as_deref(), query.is_active, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/grades/{id}",
    tag = "Grades",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<GradeDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_grade(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<GradeDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    Ok(ApiResponse::ok(
        grades_uc::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/grades",
    tag = "Grades",
    request_body = CreateGradeInput,
    responses(
        (status = 201, body = ApiResponse<GradeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_grade(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateGradeInput>,
) -> Result<ApiResponse<GradeDto>, AppError> {
    assert_permissions(&user, &["classrooms.create"])?;
    Ok(ApiResponse::created(
        grades_uc::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/grades/{id}",
    tag = "Grades",
    params(("id" = Uuid, Path)),
    request_body = UpdateGradeInput,
    responses(
        (status = 200, body = ApiResponse<GradeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_grade(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateGradeInput>,
) -> Result<ApiResponse<GradeDto>, AppError> {
    assert_permissions(&user, &["classrooms.update"])?;
    Ok(ApiResponse::ok(
        grades_uc::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/grades/{id}",
    tag = "Grades",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Tingkat berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_grade(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["classrooms.delete"])?;
    grades_uc::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
