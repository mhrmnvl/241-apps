use axum::Json;
use axum::extract::{Path, Query, State};
use serde_json::json;
use service_kit::access_control::assert_permissions;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use uuid::Uuid;

use crate::clients::account_provisioning::AccountRecord;
use crate::modules::students::domain::{
    CreateStudentWithRelationsInput, EnrollExistingAccountInput, EnrollExistingAccountResultDto,
    SaveNisRequest, StudentDto,
};
use crate::modules::students::http::dto::ToggleActiveQuery;
use crate::modules::students::use_cases::{create_with_relations, enroll, save_nis, toggle_active};
use crate::state::StudentState;

#[utoipa::path(
    post,
    path = "/students/with-relations",
    tag = "Students",
    request_body = CreateStudentWithRelationsInput,
    responses(
        (status = 201, body = ApiResponse<StudentDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_create_with_relations(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<CreateStudentWithRelationsInput>,
) -> Result<ApiResponse<StudentDto>, AppError> {
    assert_permissions(&user, &["students.create"])?;
    let created = create_with_relations::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "students.create",
        Some(created.id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(created.for_reader(&user)))
}

#[utoipa::path(
    put,
    path = "/students/nis",
    tag = "Students",
    request_body = SaveNisRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<Uuid>>),
        (status = 409)
    )
)]
pub(crate) async fn handle_save_nis(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<SaveNisRequest>,
) -> Result<ApiResponse<Vec<Uuid>>, AppError> {
    assert_permissions(&user, &["students.update"])?;
    let saved = save_nis::execute(&state.pool, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "students.save-nis",
        None,
        Some(json!({ "studentIds": saved })),
    )
    .await;
    Ok(ApiResponse::ok(saved))
}

#[utoipa::path(
    post,
    path = "/students/enroll",
    tag = "Students",
    request_body = EnrollExistingAccountInput,
    responses(
        (status = 201, body = ApiResponse<EnrollExistingAccountResultDto>),
        (status = 404),
        (status = 409),
        (status = 503)
    )
)]
pub(crate) async fn handle_enroll_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<EnrollExistingAccountInput>,
) -> Result<ApiResponse<EnrollExistingAccountResultDto>, AppError> {
    assert_permissions(&user, &["students.create"])?;
    let enrolled = enroll::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "students.enroll",
        Some(enrolled.student_id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(enrolled))
}

#[utoipa::path(
    patch,
    path = "/students/{id}/toggle-active",
    tag = "Students",
    params(("id" = Uuid, Path), ToggleActiveQuery),
    responses(
        (status = 200, body = ApiResponse<AccountRecord>),
        (status = 404)
    )
)]
pub(crate) async fn handle_toggle_active(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ToggleActiveQuery>,
) -> Result<ApiResponse<AccountRecord>, AppError> {
    assert_permissions(&user, &["students.update"])?;
    let account = toggle_active::execute(&state, id, query.is_active).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "students.change-active",
        Some(id.to_string()),
        Some(json!({ "isActive": query.is_active })),
    )
    .await;
    Ok(ApiResponse::ok(account))
}
