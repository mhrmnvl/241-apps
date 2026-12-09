use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListClassroomSupervisorsQuery;
use crate::modules::classrooms::domain::context::ClassroomContextSupervisorDto;
use crate::modules::classrooms::domain::roles::{
    ClassroomSupervisorListFilter, CreateClassroomSupervisorInput, UpdateClassroomSupervisorInput,
};
use crate::modules::classrooms::use_cases::supervisors_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/classroom-supervisors",
    tag = "Classroom Supervisors",
    params(ListClassroomSupervisorsQuery),
    responses(
        (status = 200, body = PaginatedResponse<ClassroomContextSupervisorDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classroom_supervisors(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListClassroomSupervisorsQuery>,
) -> Result<PaginatedResponse<ClassroomContextSupervisorDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ClassroomSupervisorListFilter {
        classroom_id: query.classroom_id,
        employee_id: query.employee_id,
        semester_id: query.semester_id,
    };
    let res = supervisors_uc::list_paged(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/classroom-supervisors/{id}",
    tag = "Classroom Supervisors",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ClassroomContextSupervisorDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_classroom_supervisor(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ClassroomContextSupervisorDto>, AppError> {
    assert_permissions(&user, &["classrooms.read"])?;
    Ok(ApiResponse::ok(
        supervisors_uc::get_by_id(&state, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/classroom-supervisors",
    tag = "Classroom Supervisors",
    request_body = CreateClassroomSupervisorInput,
    responses(
        (status = 201, body = ApiResponse<ClassroomContextSupervisorDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_classroom_supervisor(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateClassroomSupervisorInput>,
) -> Result<ApiResponse<ClassroomContextSupervisorDto>, AppError> {
    assert_permissions(&user, &["classrooms.create"])?;
    Ok(ApiResponse::created(
        supervisors_uc::create(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/classroom-supervisors/{id}",
    tag = "Classroom Supervisors",
    params(("id" = Uuid, Path)),
    request_body = UpdateClassroomSupervisorInput,
    responses(
        (status = 200, body = ApiResponse<ClassroomContextSupervisorDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_classroom_supervisor(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateClassroomSupervisorInput>,
) -> Result<ApiResponse<ClassroomContextSupervisorDto>, AppError> {
    assert_permissions(&user, &["classrooms.update"])?;
    Ok(ApiResponse::ok(
        supervisors_uc::update(&state, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/classroom-supervisors/{id}",
    tag = "Classroom Supervisors",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Wali kelas berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_classroom_supervisor(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["classrooms.delete"])?;
    supervisors_uc::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/classroom-supervisors",
            get(handle_list_classroom_supervisors).post(handle_create_classroom_supervisor),
        )
        .route(
            "/classroom-supervisors/{id}",
            get(handle_get_classroom_supervisor)
                .patch(handle_update_classroom_supervisor)
                .delete(handle_delete_classroom_supervisor),
        )
}
