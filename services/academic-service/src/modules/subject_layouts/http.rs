use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{ReplaceSubjectLayoutInput, SubjectLayoutEntryDto, SubjectLayoutEntryInput};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_subject_layouts_internal,
        handle_list_subject_layouts,
        handle_replace_subject_layouts,
    ),
    components(schemas(
        SubjectLayoutEntryDto,
        SubjectLayoutEntryInput,
        ReplaceSubjectLayoutInput,
    ))
)]
pub(crate) struct SubjectLayoutsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/subject-layouts/by-grade/{gradeId}",
            get(handle_list_subject_layouts_internal),
        )
        .route(
            "/subject-layouts/{gradeId}",
            get(handle_list_subject_layouts).put(handle_replace_subject_layouts),
        )
}

#[utoipa::path(
    get,
    path = "/subject-layouts/by-grade/{gradeId}",
    tag = "Subject Layouts Internal",
    params(("gradeId" = Uuid, Path)),
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SubjectLayoutEntryDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_subject_layouts_internal(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Path(grade_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SubjectLayoutEntryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_by_grade(&state.pool, grade_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/subject-layouts/{gradeId}",
    tag = "Subject Layouts",
    params(("gradeId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<Vec<SubjectLayoutEntryDto>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_subject_layouts(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(grade_id): Path<Uuid>,
) -> Result<ApiResponse<Vec<SubjectLayoutEntryDto>>, AppError> {
    assert_permissions(&user, &["subjects.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list_by_grade(&state.pool, grade_id).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/subject-layouts/{gradeId}",
    tag = "Subject Layouts",
    params(("gradeId" = Uuid, Path)),
    request_body = ReplaceSubjectLayoutInput,
    responses(
        (status = 200, body = ApiResponse<Vec<SubjectLayoutEntryDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_replace_subject_layouts(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(grade_id): Path<Uuid>,
    Json(input): Json<ReplaceSubjectLayoutInput>,
) -> Result<ApiResponse<Vec<SubjectLayoutEntryDto>>, AppError> {
    assert_permissions(&user, &["subjects.update"])?;
    Ok(ApiResponse::ok(
        use_cases::replace_for_grade(&state.pool, grade_id, input).await?,
    ))
}
