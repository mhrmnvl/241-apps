use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListClassroomsQuery;
use crate::modules::classrooms::domain::{
    ClassroomDto, ClassroomListFilter, CopyClassroomsInput, CopyClassroomsResultDto,
    CreateClassroomInput, UpdateClassroomInput,
};
use crate::modules::classrooms::use_cases::{copy, crud};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/classrooms",
    tag = "Classrooms",
    params(ListClassroomsQuery),
    responses(
        (status = 200, body = PaginatedResponse<ClassroomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListClassroomsQuery>,
) -> Result<PaginatedResponse<ClassroomDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ClassroomListFilter {
        academic_year_id: query.academic_year_id,
        grade_id: query.grade_id,
        search: query.search.as_deref(),
        is_active: query.is_active,
    };
    let res = crud::list_paged(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/classrooms/{id}",
    tag = "Classrooms",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ClassroomDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_classroom(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ClassroomDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/classrooms",
    tag = "Classrooms",
    request_body = CreateClassroomInput,
    responses(
        (status = 201, body = ApiResponse<ClassroomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_classroom(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateClassroomInput>,
) -> Result<ApiResponse<ClassroomDto>, AppError> {
    assert_permissions(&user, &["classrooms.create"])?;
    Ok(ApiResponse::created(
        crud::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/classrooms/copy",
    tag = "Classrooms",
    request_body = CopyClassroomsInput,
    responses(
        (status = 201, body = ApiResponse<CopyClassroomsResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_copy_classrooms(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CopyClassroomsInput>,
) -> Result<ApiResponse<CopyClassroomsResultDto>, AppError> {
    assert_permissions(&user, &["classrooms.create"])?;
    Ok(ApiResponse::created(
        copy::copy_to_academic_year(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/classrooms/{id}",
    tag = "Classrooms",
    params(("id" = Uuid, Path)),
    request_body = UpdateClassroomInput,
    responses(
        (status = 200, body = ApiResponse<ClassroomDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_classroom(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateClassroomInput>,
) -> Result<ApiResponse<ClassroomDto>, AppError> {
    assert_permissions(&user, &["classrooms.update"])?;
    Ok(ApiResponse::ok(crud::update(&state, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/classrooms/{id}",
    tag = "Classrooms",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Kelas berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_classroom(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["classrooms.delete"])?;
    crud::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
