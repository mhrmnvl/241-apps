use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::graduations::domain::{
    CreateStudentGraduationInput, ListGraduationsFilter, StudentGraduationDto,
    UpdateStudentGraduationInput,
};
use crate::modules::graduations::http::dto::ListGraduationsQuery;
use crate::modules::graduations::use_cases::{create, delete, get, list, update};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/student-graduations",
    tag = "Graduations",
    params(ListGraduationsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentGraduationDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_graduations(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListGraduationsQuery>,
) -> Result<PaginatedResponse<StudentGraduationDto>, AppError> {
    assert_permissions(&user, &["graduations.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ListGraduationsFilter {
        academic_year_id: query.academic_year_id,
        search: query.search,
    };
    let result = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        result.items,
        result.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/student-graduations/{id}",
    tag = "Graduations",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentGraduationDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_graduation(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentGraduationDto>, AppError> {
    assert_permissions(&user, &["graduations.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/student-graduations",
    tag = "Graduations",
    request_body = CreateStudentGraduationInput,
    responses(
        (status = 201, body = ApiResponse<StudentGraduationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_graduation(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateStudentGraduationInput>,
) -> Result<ApiResponse<StudentGraduationDto>, AppError> {
    assert_permissions(&user, &["graduations.create"])?;
    Ok(ApiResponse::created(create::execute(&state, input).await?))
}

#[utoipa::path(
    patch,
    path = "/student-graduations/{id}",
    tag = "Graduations",
    params(("id" = Uuid, Path)),
    request_body = UpdateStudentGraduationInput,
    responses(
        (status = 200, body = ApiResponse<StudentGraduationDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_graduation(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateStudentGraduationInput>,
) -> Result<ApiResponse<StudentGraduationDto>, AppError> {
    assert_permissions(&user, &["graduations.update"])?;
    Ok(ApiResponse::ok(update::execute(&state, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/student-graduations/{id}",
    tag = "Graduations",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kelulusan berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_graduation(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["graduations.delete"])?;
    delete::execute(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
