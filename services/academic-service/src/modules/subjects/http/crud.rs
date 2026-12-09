use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListSubjectsQuery;
use crate::modules::subjects::domain::{
    CreateSubjectInput, SubjectDto, SubjectRecordDto, UpdateSubjectInput,
};
use crate::modules::subjects::use_cases::crud;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/subjects",
    tag = "Subjects",
    params(ListSubjectsQuery),
    responses(
        (status = 200, body = PaginatedResponse<SubjectDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_subjects(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListSubjectsQuery>,
) -> Result<PaginatedResponse<SubjectDto>, AppError> {
    assert_permissions(&user, &["subjects.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let res = crud::list_paged(&state, query.search.as_deref(), page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/subjects/{id}",
    tag = "Subjects",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SubjectDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SubjectDto>, AppError> {
    assert_permissions(&user, &["subjects.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/subjects",
    tag = "Subjects",
    request_body = CreateSubjectInput,
    responses(
        (status = 201, body = ApiResponse<SubjectRecordDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateSubjectInput>,
) -> Result<ApiResponse<SubjectRecordDto>, AppError> {
    assert_permissions(&user, &["subjects.create"])?;
    Ok(ApiResponse::created(
        crud::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/subjects/{id}",
    tag = "Subjects",
    params(("id" = Uuid, Path)),
    request_body = UpdateSubjectInput,
    responses(
        (status = 200, body = ApiResponse<SubjectRecordDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSubjectInput>,
) -> Result<ApiResponse<SubjectRecordDto>, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    Ok(ApiResponse::ok(crud::update(&state.pool, id, input).await?))
}

#[utoipa::path(
    delete,
    path = "/subjects/{id}",
    tag = "Subjects",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Mata pelajaran berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_subject(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["subjects.delete"])?;
    crud::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
