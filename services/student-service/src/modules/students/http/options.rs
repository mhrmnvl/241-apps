use axum::Json;
use axum::extract::{Query, State};
use platform_core::caller::Caller;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::dto::{parse_optional_status, parse_optional_uuid};
use crate::modules::students::domain::update_inputs::ListStudentsFilter;
use crate::modules::students::domain::{StudentOptionDto, StudentSortKey, StudentStatus};
use crate::modules::students::use_cases::{internal_reads, list};
use crate::state::StudentState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentOptionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub semester_id: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub classroom_id: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub grade_id: Option<String>,
    #[param(value_type = Option<StudentStatus>)]
    pub status: Option<String>,
    pub is_active: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/students/options",
    tag = "Students",
    params(StudentOptionsQuery),
    security(("bearerAuth" = []), ("provisioningToken" = [])),
    responses(
        (status = 200, body = PaginatedResponse<StudentOptionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_student_options(
    caller: Caller,
    State(state): State<StudentState>,
    Query(query): Query<StudentOptionsQuery>,
) -> Result<PaginatedResponse<StudentOptionDto>, AppError> {
    caller.assert_permissions(&["students.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListStudentsFilter {
        search: query.search,
        semester_id: parse_optional_uuid(query.semester_id.as_deref(), "semesterId")?,
        classroom_id: parse_optional_uuid(query.classroom_id.as_deref(), "classroomId")?,
        grade_id: parse_optional_uuid(query.grade_id.as_deref(), "gradeId")?,
        status: parse_optional_status(query.status.as_deref())?,
        is_active: query.is_active,
        sort_by: Some(StudentSortKey::Name),
        sort_order: SortOrder::Asc,
    };
    let result = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        result.items.into_iter().map(Into::into).collect(),
        result.total,
        page.page,
        page.limit,
    ))
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentUserIdsInput {
    pub user_ids: Vec<Uuid>,
}

#[utoipa::path(
    post,
    path = "/students/by-user-ids",
    tag = "Students",
    request_body = StudentUserIdsInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentOptionDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_user_ids(
    _token: ProvisioningToken,
    State(state): State<StudentState>,
    Json(input): Json<StudentUserIdsInput>,
) -> Result<ApiResponse<Vec<StudentOptionDto>>, AppError> {
    Ok(ApiResponse::ok(
        internal_reads::by_user_ids(&state, &input.user_ids).await?,
    ))
}
