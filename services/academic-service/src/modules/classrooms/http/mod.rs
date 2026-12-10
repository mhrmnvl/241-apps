mod crud;
mod dto;
mod internal;
mod internal_lookups;
mod structures;
mod supervisors;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::classrooms::domain::context::{
    ClassroomBasicRefDto, ClassroomContextClassroomRefDto, ClassroomContextDto,
    ClassroomContextSemesterRefDto, ClassroomContextStructureDto, ClassroomContextSubjectDto,
    ClassroomContextSubjectRefDto, ClassroomContextSupervisorDto,
};
use crate::modules::classrooms::domain::roles::{
    CreateClassroomStructureInput, CreateClassroomSupervisorInput, UpdateClassroomStructureInput,
    UpdateClassroomSupervisorInput,
};
use crate::modules::classrooms::domain::{
    ClassroomAcademicYearRefDto, ClassroomDetailDto, ClassroomDto, ClassroomGradeRefDto,
    ClassroomSummaryDto, ClassroomSupervisorInlineDto, CopyClassroomsInput,
    CopyClassroomsResultDto, CreateClassroomInput, GradeLevelRefDto, SupervisedClassroomDto,
    SupervisesClassroomDto, UpdateClassroomInput,
};
use crate::modules::classrooms::http::dto::ClassroomIdsRequest;
use crate::shared::person_refs::{
    EmployeePersonRef, StudentPersonRef, UserProfileNameDto, UserRefDto,
};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud::handle_list_classrooms,
        crud::handle_get_classroom,
        crud::handle_create_classroom,
        crud::handle_copy_classrooms,
        crud::handle_update_classroom,
        crud::handle_delete_classroom,
        internal::handle_list_classrooms_internal,
        internal::handle_list_classroom_codes,
        internal::handle_list_grade_levels,
        internal::handle_get_classroom_by_code,
        internal::handle_list_classrooms_by_ids,
        internal::handle_list_classrooms_by_academic_year,
        internal_lookups::handle_list_supervised_classrooms,
        internal_lookups::handle_check_supervises_classroom,
        internal_lookups::handle_get_classroom_context,
        internal_lookups::handle_get_classroom_detail,
        internal_lookups::handle_get_classroom_summary,
        supervisors::handle_list_classroom_supervisors,
        supervisors::handle_get_classroom_supervisor,
        supervisors::handle_create_classroom_supervisor,
        supervisors::handle_update_classroom_supervisor,
        supervisors::handle_delete_classroom_supervisor,
        structures::handle_list_classroom_structures,
        structures::handle_create_classroom_structure,
        structures::handle_update_classroom_structure,
        structures::handle_delete_classroom_structure,
    ),
    components(schemas(
        ClassroomDto,
        ClassroomGradeRefDto,
        ClassroomAcademicYearRefDto,
        ClassroomSupervisorInlineDto,
        ClassroomDetailDto,
        ClassroomSummaryDto,
        GradeLevelRefDto,
        SupervisedClassroomDto,
        SupervisesClassroomDto,
        CopyClassroomsResultDto,
        CreateClassroomInput,
        UpdateClassroomInput,
        CopyClassroomsInput,
        CreateClassroomSupervisorInput,
        UpdateClassroomSupervisorInput,
        CreateClassroomStructureInput,
        UpdateClassroomStructureInput,
        ClassroomIdsRequest,
        ClassroomBasicRefDto,
        ClassroomContextSemesterRefDto,
        ClassroomContextStructureDto,
        ClassroomContextSupervisorDto,
        ClassroomContextSubjectRefDto,
        ClassroomContextClassroomRefDto,
        ClassroomContextSubjectDto,
        ClassroomContextDto,
        EmployeePersonRef,
        StudentPersonRef,
        UserRefDto,
        UserProfileNameDto,
    ))
)]
pub(crate) struct ClassroomsApi;

fn public_router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/classrooms",
            get(crud::handle_list_classrooms).post(crud::handle_create_classroom),
        )
        .route("/classrooms/copy", post(crud::handle_copy_classrooms))
        .route(
            "/classrooms/{id}",
            get(crud::handle_get_classroom)
                .patch(crud::handle_update_classroom)
                .delete(crud::handle_delete_classroom),
        )
}

fn internal_router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/classrooms/list",
            get(internal::handle_list_classrooms_internal),
        )
        .route(
            "/classrooms/codes",
            get(internal::handle_list_classroom_codes),
        )
        .route(
            "/classrooms/grade-levels",
            get(internal::handle_list_grade_levels),
        )
        .route(
            "/classrooms/supervised",
            get(internal_lookups::handle_list_supervised_classrooms),
        )
        .route(
            "/classrooms/supervises",
            get(internal_lookups::handle_check_supervises_classroom),
        )
        .route(
            "/classrooms/by-code/{code}",
            get(internal::handle_get_classroom_by_code),
        )
        .route(
            "/classrooms/by-ids",
            post(internal::handle_list_classrooms_by_ids),
        )
        .route(
            "/classrooms/by-academic-year/{academicYearId}",
            get(internal::handle_list_classrooms_by_academic_year),
        )
        .route(
            "/classrooms/{id}/context",
            get(internal_lookups::handle_get_classroom_context),
        )
        .route(
            "/classrooms/{id}/detail",
            get(internal_lookups::handle_get_classroom_detail),
        )
        .route(
            "/classrooms/{id}/summary",
            get(internal_lookups::handle_get_classroom_summary),
        )
}

pub(crate) fn router() -> Router<AcademicState> {
    public_router()
        .merge(internal_router())
        .merge(supervisors::router())
        .merge(structures::router())
}
