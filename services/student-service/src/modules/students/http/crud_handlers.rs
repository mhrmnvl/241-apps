use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::patch::PatchBody;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use crate::modules::students::domain::update_inputs::ListStudentsFilter;
use crate::modules::students::domain::{
    CreateStudentInput, StudentCreatedDto, StudentDto, UpdateStudentInput,
};
use crate::modules::students::http::dto::{
    ListStudentsQuery, parse_optional_status, parse_optional_uuid,
};
use crate::modules::students::use_cases::{create, delete, get, list, update};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/students",
    tag = "Students",
    params(ListStudentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_students(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ListStudentsQuery>,
) -> Result<PaginatedResponse<StudentDto>, AppError> {
    assert_permissions(&user, &["students.read"])?;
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
        sort_by: query.sort_by,
        sort_order: query.sort_order.unwrap_or(SortOrder::Asc),
    };
    let result = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        result.items,
        result.total,
        page.page,
        page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/students/{id}",
    tag = "Students",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<StudentDto>, AppError> {
    assert_permissions(&user, &["students.read"])?;
    Ok(ApiResponse::ok(
        get::execute(&state, id).await?.for_reader(&user),
    ))
}

#[utoipa::path(
    post,
    path = "/students",
    tag = "Students",
    request_body = CreateStudentInput,
    responses(
        (status = 201, body = ApiResponse<StudentCreatedDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateStudentInput>,
) -> Result<ApiResponse<StudentCreatedDto>, AppError> {
    assert_permissions(&user, &["students.create"])?;
    let created = create::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "students.create",
        Some(created.id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/students/{id}",
    tag = "Students",
    params(("id" = Uuid, Path)),
    request_body = UpdateStudentInput,
    responses(
        (status = 200, body = ApiResponse<StudentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    body: PatchBody<UpdateStudentInput>,
) -> Result<ApiResponse<StudentDto>, AppError> {
    assert_permissions(&user, &["students.update"])?;
    let updated = update::execute(&state, id, body.input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "students.update",
        Some(id.to_string()),
        Some(json!({ "fields": body.fields })),
    )
    .await;
    Ok(ApiResponse::ok(updated.for_reader(&user)))
}

#[utoipa::path(
    delete,
    path = "/students/{id}",
    tag = "Students",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Student deleted"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["students.delete"])?;
    delete::execute(&state, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "students.delete",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
