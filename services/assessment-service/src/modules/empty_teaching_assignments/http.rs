use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use serde::Deserialize;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::dto::{
    AssignmentSemesterDto, EmptyTeachingAssignmentDto, EmptyTeachingAssignmentListDto,
};
use super::use_cases;
use crate::state::AssessmentState;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
struct ListQuery {
    semester_id: Option<Uuid>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
struct RemovalQuery {
    semester_id: Uuid,
    version: String,
}

#[derive(OpenApi)]
#[openapi(
    paths(handle_list_empty_assignments, handle_delete_empty_assignment),
    components(schemas(
        EmptyTeachingAssignmentDto,
        EmptyTeachingAssignmentListDto,
        AssignmentSemesterDto
    ))
)]
pub(crate) struct EmptyTeachingAssignmentsApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/empty-teaching-assignments",
            get(handle_list_empty_assignments),
        )
        .route(
            "/empty-teaching-assignments/{id}",
            delete(handle_delete_empty_assignment),
        )
}

#[utoipa::path(
    get, path = "/empty-teaching-assignments", tag = "Empty Teaching Assignments",
    params(ListQuery), responses((status = 200, body = ApiResponse<EmptyTeachingAssignmentListDto>))
)]
async fn handle_list_empty_assignments(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ListQuery>,
) -> Result<ApiResponse<EmptyTeachingAssignmentListDto>, AppError> {
    assert_permissions(&user, &["teaching-assignments.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state, query.semester_id).await?,
    ))
}

#[utoipa::path(
    delete, path = "/empty-teaching-assignments/{id}", tag = "Empty Teaching Assignments",
    params(("id" = Uuid, Path), RemovalQuery), responses((status = 204), (status = 409))
)]
async fn handle_delete_empty_assignment(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    Query(query): Query<RemovalQuery>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["teaching-assignments.delete"])?;
    use_cases::remove(&state, &user, id, query.semester_id, &query.version).await?;
    Ok(StatusCode::NO_CONTENT)
}
