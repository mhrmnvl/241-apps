mod crud;
mod dto;
mod internal;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::subjects::domain::{
    CreateSubjectInput, SubjectAssignmentClassroomDto, SubjectAssignmentEmployeeDto,
    SubjectAssignmentEmployeeUserDto, SubjectCountDto, SubjectDto, SubjectRecordDto,
    SubjectSummaryDto, SubjectTeachingAssignmentDto, UpdateSubjectInput,
};
use crate::modules::subjects::http::dto::SubjectIdsRequest;
use crate::shared::person_refs::UserProfileNameDto;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud::handle_list_subjects,
        crud::handle_get_subject,
        crud::handle_create_subject,
        crud::handle_update_subject,
        crud::handle_delete_subject,
        internal::handle_list_subjects_by_ids,
    ),
    components(schemas(
        SubjectDto,
        SubjectCountDto,
        SubjectTeachingAssignmentDto,
        SubjectAssignmentClassroomDto,
        SubjectAssignmentEmployeeDto,
        SubjectAssignmentEmployeeUserDto,
        SubjectRecordDto,
        SubjectSummaryDto,
        CreateSubjectInput,
        UpdateSubjectInput,
        SubjectIdsRequest,
        UserProfileNameDto,
    ))
)]
pub(crate) struct SubjectsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/subjects",
            get(crud::handle_list_subjects).post(crud::handle_create_subject),
        )
        .route(
            "/subjects/by-ids",
            post(internal::handle_list_subjects_by_ids),
        )
        .route(
            "/subjects/{id}",
            get(crud::handle_get_subject)
                .patch(crud::handle_update_subject)
                .delete(crud::handle_delete_subject),
        )
}
