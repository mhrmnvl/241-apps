use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::ListSemestersQuery;
use crate::modules::semesters::domain::{
    CreateSemesterInput, SemesterDto, SemesterListFilter, UpdateSemesterInput,
};
use crate::modules::semesters::use_cases::{crud, lifecycle};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/semesters",
    tag = "Semesters",
    params(ListSemestersQuery),
    responses(
        (status = 200, body = PaginatedResponse<SemesterDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListSemestersQuery>,
) -> Result<PaginatedResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = SemesterListFilter {
        search: query.search.as_deref(),
        academic_year_id: query.academic_year_id,
        is_active: query.is_active,
    };
    let res = crud::list_paged(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/semesters/{id}",
    tag = "Semesters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SemesterDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/semesters",
    tag = "Semesters",
    request_body = CreateSemesterInput,
    responses(
        (status = 201, body = ApiResponse<SemesterDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateSemesterInput>,
) -> Result<ApiResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.create"])?;
    Ok(ApiResponse::created(
        crud::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/semesters/{id}",
    tag = "Semesters",
    params(("id" = Uuid, Path)),
    request_body = UpdateSemesterInput,
    responses(
        (status = 200, body = ApiResponse<SemesterDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSemesterInput>,
) -> Result<ApiResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.update"])?;
    Ok(ApiResponse::ok(crud::update(&state, id, input).await?))
}

#[utoipa::path(
    patch,
    path = "/semesters/{id}/activate",
    tag = "Semesters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SemesterDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_activate_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.update"])?;
    let changed = lifecycle::activate(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "semesters.activate",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::ok(changed))
}

#[utoipa::path(
    patch,
    path = "/semesters/{id}/deactivate",
    tag = "Semesters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<SemesterDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_deactivate_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SemesterDto>, AppError> {
    assert_permissions(&user, &["semesters.update"])?;
    let changed = lifecycle::deactivate(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "semesters.deactivate",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::ok(changed))
}

#[utoipa::path(
    delete,
    path = "/semesters/{id}",
    tag = "Semesters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Semester deleted"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["semesters.delete"])?;
    lifecycle::delete(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
