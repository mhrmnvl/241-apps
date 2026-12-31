mod crud;
mod dto;
mod internal;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::teaching_assignments::domain::{
    AssignmentRemovalDto, CreateTeachingAssignmentInput, CreateTeachingAssignmentsResultDto,
    RemoveEmptyAssignmentRequest, SkippedClassroomDto, TeachingAssignmentAcademicYearRefDto,
    TeachingAssignmentClassroomRefDto, TeachingAssignmentDetailDto, TeachingAssignmentDto,
    TeachingAssignmentEmployeeDto, TeachingAssignmentExistsDto, TeachingAssignmentGradeRefDto,
    TeachingAssignmentRefDto, TeachingAssignmentSemesterRefDto, TeachingAssignmentSubjectRefDto,
    TeachingLoadDto, UnscheduledAssignmentDto, UpdateTeachingAssignmentInput,
};
use crate::modules::teaching_assignments::http::dto::TeachingAssignmentIdsRequest;
use crate::shared::person_refs::{UserProfileNameDto, UserRefDto};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud::handle_list_teaching_assignments,
        crud::handle_list_my_teaching_assignments,
        crud::handle_get_teaching_assignment,
        crud::handle_create_teaching_assignment,
        crud::handle_update_teaching_assignment,
        crud::handle_delete_teaching_assignment,
        internal::handle_list_by_ids,
        internal::handle_find,
        internal::handle_by_employee,
        internal::handle_by_classroom,
        internal::handle_employee_ids,
        internal::handle_load,
        internal::handle_exists,
        internal::handle_list_unscheduled_assignments,
        internal::handle_remove_empty_assignment,
    ),
    components(schemas(
        UserProfileNameDto,
        UserRefDto,
        TeachingAssignmentEmployeeDto,
        TeachingAssignmentSubjectRefDto,
        TeachingAssignmentGradeRefDto,
        TeachingAssignmentClassroomRefDto,
        TeachingAssignmentAcademicYearRefDto,
        TeachingAssignmentSemesterRefDto,
        TeachingAssignmentDto,
        SkippedClassroomDto,
        CreateTeachingAssignmentsResultDto,
        CreateTeachingAssignmentInput,
        UpdateTeachingAssignmentInput,
        TeachingAssignmentIdsRequest,
        TeachingAssignmentDetailDto,
        TeachingAssignmentRefDto,
        TeachingLoadDto,
        TeachingAssignmentExistsDto,
        UnscheduledAssignmentDto,
        RemoveEmptyAssignmentRequest,
        AssignmentRemovalDto,
    ))
)]
pub(crate) struct TeachingAssignmentsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/teaching-assignments",
            get(crud::handle_list_teaching_assignments)
                .post(crud::handle_create_teaching_assignment),
        )
        .route(
            "/teaching-assignments/me",
            get(crud::handle_list_my_teaching_assignments),
        )
        .route(
            "/teaching-assignments/by-ids",
            post(internal::handle_list_by_ids),
        )
        .route("/teaching-assignments/find", get(internal::handle_find))
        .route(
            "/teaching-assignments/by-employee",
            get(internal::handle_by_employee),
        )
        .route(
            "/teaching-assignments/by-classroom",
            get(internal::handle_by_classroom),
        )
        .route(
            "/teaching-assignments/employee-ids",
            get(internal::handle_employee_ids),
        )
        .route("/teaching-assignments/load", get(internal::handle_load))
        .route(
            "/teaching-assignments/unscheduled",
            get(internal::handle_list_unscheduled_assignments),
        )
        .route(
            "/teaching-assignments/{id}/remove-empty",
            post(internal::handle_remove_empty_assignment),
        )
        .route(
            "/teaching-assignments/{id}/exists",
            get(internal::handle_exists),
        )
        .route(
            "/teaching-assignments/{id}",
            get(crud::handle_get_teaching_assignment)
                .patch(crud::handle_update_teaching_assignment)
                .delete(crud::handle_delete_teaching_assignment),
        )
}
