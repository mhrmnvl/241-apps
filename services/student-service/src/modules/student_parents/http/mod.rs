pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;

use crate::modules::student_parents::domain::{
    CreateStudentParentInput, ParentRelation, StudentParentDto, StudentParentNamedRefDto,
    StudentParentParentDto, StudentParentStudentDto, StudentParentStudentUserDto,
    StudentParentStudentUserProfileDto, UpdateStudentParentInput,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_student_parents,
        handlers::handle_get_student_parent,
        handlers::handle_create_student_parent,
        handlers::handle_update_student_parent,
        handlers::handle_delete_student_parent,
    ),
    components(schemas(
        ParentRelation,
        StudentParentNamedRefDto,
        StudentParentParentDto,
        StudentParentStudentUserProfileDto,
        StudentParentStudentUserDto,
        StudentParentStudentDto,
        StudentParentDto,
        CreateStudentParentInput,
        UpdateStudentParentInput,
    ))
)]
pub struct StudentParentsApi;

pub(crate) fn router() -> Router<StudentState> {
    Router::new()
        .route(
            "/student-parents",
            get(handlers::handle_list_student_parents).post(handlers::handle_create_student_parent),
        )
        .route(
            "/student-parents/{id}",
            get(handlers::handle_get_student_parent)
                .patch(handlers::handle_update_student_parent)
                .delete(handlers::handle_delete_student_parent),
        )
}
