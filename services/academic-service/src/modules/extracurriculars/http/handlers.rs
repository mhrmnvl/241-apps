use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::dto::ExtracurricularSemesterQuery;
use crate::modules::extracurriculars::domain::{
    ExtracurricularDto, SaveExtracurricularInput, SaveExtracurricularMembersInput,
};
use crate::modules::extracurriculars::use_cases::{crud, members};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/extracurriculars",
    tag = "Extracurriculars",
    params(ExtracurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ExtracurricularDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_extracurriculars(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ExtracurricularSemesterQuery>,
) -> Result<ApiResponse<Vec<ExtracurricularDto>>, AppError> {
    assert_permissions(&user, &["extracurriculars.read"])?;
    Ok(ApiResponse::ok(
        crud::list(&state.pool, query.semester_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/extracurriculars",
    tag = "Extracurriculars",
    request_body = SaveExtracurricularInput,
    responses(
        (status = 204, description = "Extracurricular created"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_extracurricular(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<SaveExtracurricularInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["extracurriculars.manage"])?;
    crud::create(&state.pool, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    patch,
    path = "/extracurriculars/{id}",
    tag = "Extracurriculars",
    params(("id" = Uuid, Path)),
    request_body = SaveExtracurricularInput,
    responses(
        (status = 204, description = "Extracurricular updated"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_extracurricular(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<SaveExtracurricularInput>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["extracurriculars.manage"])?;
    crud::update(&state.pool, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/extracurriculars/{id}",
    tag = "Extracurriculars",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Extracurricular deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_extracurricular(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["extracurriculars.manage"])?;
    crud::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/extracurriculars/{id}/members",
    tag = "Extracurriculars",
    params(("id" = Uuid, Path), ExtracurricularSemesterQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_members(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ExtracurricularSemesterQuery>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    assert_any_permission(
        &user,
        &["extracurriculars.read", "extracurricular-members.manage"],
    )?;
    Ok(ApiResponse::ok(
        members::list_members(&state.pool, id, query.semester_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/extracurriculars/{id}/members",
    tag = "Extracurriculars",
    params(("id" = Uuid, Path), ExtracurricularSemesterQuery),
    request_body = SaveExtracurricularMembersInput,
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_put_members(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ExtracurricularSemesterQuery>,
    Json(body): Json<SaveExtracurricularMembersInput>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    assert_any_permission(
        &user,
        &["extracurriculars.manage", "extracurricular-members.manage"],
    )?;
    Ok(ApiResponse::ok(
        members::sync_members(&state, &user, id, query.semester_id, &body.enrollment_ids).await?,
    ))
}
