use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::patch::PatchBody;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use crate::modules::student_parents::domain::{
    CreateStudentParentInput, ListStudentParentsFilter, StudentParentDto, UpdateStudentParentInput,
};
use crate::modules::student_parents::http::dto::ListStudentParentsQuery;
use crate::modules::student_parents::use_cases::{create, delete, get, list, update};
use crate::shared::personal::may_read_personal;
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/student-parents",
    tag = "Student Parents",
    params(ListStudentParentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentParentDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_student_parents(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListStudentParentsQuery>,
) -> Result<PaginatedResponse<StudentParentDto>, AppError> {
    assert_permissions(&user, &["students.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListStudentParentsFilter {
        student_id: query.student_id,
        parent_id: query.parent_id,
        relation: query.relation,
        is_primary: query.is_primary,
        search: query.search,
        search_personal: may_read_personal(&user),
    };
    let result = list::execute(&state, &filter, page).await?;
    let items = result.items.into_iter().map(|item| item.for_reader(&user));
    Ok(PaginatedResponse::new(
        items.collect(),
        result.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/student-parents/{id}",
    tag = "Student Parents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentParentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_student_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentParentDto>, AppError> {
    assert_permissions(&user, &["students.read"])?;
    Ok(ApiResponse::ok(
        get::execute(&state, id).await?.for_reader(&user),
    ))
}

#[utoipa::path(
    post,
    path = "/student-parents",
    tag = "Student Parents",
    request_body = CreateStudentParentInput,
    responses(
        (status = 201, body = ApiResponse<StudentParentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_student_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateStudentParentInput>,
) -> Result<ApiResponse<StudentParentDto>, AppError> {
    assert_permissions(&user, &["students.create"])?;
    let created = create::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "student-parents.create",
        Some(created.id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(created.for_reader(&user)))
}

#[utoipa::path(
    patch,
    path = "/student-parents/{id}",
    tag = "Student Parents",
    params(("id" = Uuid, Path)),
    request_body = UpdateStudentParentInput,
    responses(
        (status = 200, body = ApiResponse<StudentParentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_student_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    body: PatchBody<UpdateStudentParentInput>,
) -> Result<ApiResponse<StudentParentDto>, AppError> {
    assert_permissions(&user, &["students.update"])?;
    let updated = update::execute(&state, id, body.input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "student-parents.update",
        Some(id.to_string()),
        Some(json!({ "fields": body.fields })),
    )
    .await;
    Ok(ApiResponse::ok(updated.for_reader(&user)))
}

#[utoipa::path(
    delete,
    path = "/student-parents/{id}",
    tag = "Student Parents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Student-parent link deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_student_parent(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["students.delete"])?;
    delete::execute(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-parents.delete",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
