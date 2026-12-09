use axum::extract::State;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::students::domain::{MyClassroomDto, StudentDto};
use crate::modules::students::use_cases::{get_me, get_my_classroom};
use crate::state::StudentState;

#[utoipa::path(
    get,
    path = "/students/me",
    tag = "Students",
    responses(
        (status = 200, body = ApiResponse<StudentDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_student(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
) -> Result<ApiResponse<StudentDto>, AppError> {
    assert_permissions(&user, &["students.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(get_me::execute(&state, user_id).await?))
}

#[utoipa::path(
    get,
    path = "/students/me/classroom",
    tag = "Students",
    responses(
        (status = 200, body = ApiResponse<Option<MyClassroomDto>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_classroom(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
) -> Result<ApiResponse<Option<MyClassroomDto>>, AppError> {
    assert_permissions(&user, &["classrooms.read-own"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        get_my_classroom::execute(&state, user_id).await?,
    ))
}
