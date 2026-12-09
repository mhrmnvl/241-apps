use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListClassroomStructuresQuery;
use crate::modules::classrooms::domain::context::ClassroomContextStructureDto;
use crate::modules::classrooms::domain::roles::{
    ClassroomStructureListFilter, CreateClassroomStructureInput, UpdateClassroomStructureInput,
};
use crate::modules::classrooms::use_cases::structures_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/classroom-structures",
    tag = "Classroom Structures",
    params(ListClassroomStructuresQuery),
    responses(
        (status = 200, body = PaginatedResponse<ClassroomContextStructureDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classroom_structures(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListClassroomStructuresQuery>,
) -> Result<PaginatedResponse<ClassroomContextStructureDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ClassroomStructureListFilter {
        classroom_id: query.classroom_id,
        semester_id: query.semester_id,
    };
    let res = structures_uc::list_paged(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    post,
    path = "/classroom-structures",
    tag = "Classroom Structures",
    request_body = CreateClassroomStructureInput,
    responses(
        (status = 201, body = ApiResponse<ClassroomContextStructureDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_classroom_structure(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateClassroomStructureInput>,
) -> Result<ApiResponse<ClassroomContextStructureDto>, AppError> {
    assert_permissions(&user, &["classrooms.create"])?;
    Ok(ApiResponse::created(
        structures_uc::create(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/classroom-structures/{id}",
    tag = "Classroom Structures",
    params(("id" = Uuid, Path)),
    request_body = UpdateClassroomStructureInput,
    responses(
        (status = 200, body = ApiResponse<ClassroomContextStructureDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_classroom_structure(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateClassroomStructureInput>,
) -> Result<ApiResponse<ClassroomContextStructureDto>, AppError> {
    assert_permissions(&user, &["classrooms.update"])?;
    Ok(ApiResponse::ok(
        structures_uc::update(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/classroom-structures/{id}",
    tag = "Classroom Structures",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Struktur kelas berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_classroom_structure(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["classrooms.delete"])?;
    structures_uc::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/classroom-structures",
            get(handle_list_classroom_structures).post(handle_create_classroom_structure),
        )
        .route(
            "/classroom-structures/{id}",
            patch(handle_update_classroom_structure).delete(handle_delete_classroom_structure),
        )
}
