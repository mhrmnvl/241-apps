use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use service_kit::error::AppError;
use service_kit::provisioning::ProvisioningToken;
use service_kit::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{ListSubjectPlacesRequest, SubjectLayoutEntryDto};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_list_subject_layouts_internal, handle_list_subject_places),
    components(schemas(SubjectLayoutEntryDto, ListSubjectPlacesRequest))
)]
pub(crate) struct SubjectLayoutsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/subject-layouts/by-grade/{gradeId}",
            get(handle_list_subject_layouts_internal),
        )
        .route(
            "/subject-layouts/by-subjects",
            post(handle_list_subject_places),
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
    post,
    path = "/subject-layouts/by-subjects",
    tag = "Subject Layouts Internal",
    request_body = ListSubjectPlacesRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, description = "Places of the subjects, deleted ones included", body = ApiResponse<Vec<SubjectLayoutEntryDto>>),
    )
)]
pub(crate) async fn handle_list_subject_places(
    _token: ProvisioningToken,
    State(state): State<AcademicState>,
    Json(request): Json<ListSubjectPlacesRequest>,
) -> Result<ApiResponse<Vec<SubjectLayoutEntryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_by_ids(&state.pool, &request.ids).await?,
    ))
}
