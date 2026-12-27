pub(crate) mod crud_handlers;
pub(crate) mod dto;
pub(crate) mod import_export_handlers;
pub(crate) mod internal_dto;
pub(crate) mod internal_handlers;
pub(crate) mod lifecycle_handlers;
pub(crate) mod me_handlers;
pub(crate) mod options;

use axum::Router;
use axum::routing::{get, patch, post, put};
use utoipa::OpenApi;

use crate::clients::academic_lookup::{
    ContextAcademicYearRef, ContextClassroomItem, ContextClassroomRef, ContextEmployeeRef,
    ContextGradeRef, ContextProfileName, ContextSemesterRef, ContextStructureItem,
    ContextStudentRef, ContextSubjectRef, ContextSupervisorItem, ContextTeachingAssignment,
    ContextUserRef,
};
use crate::clients::account_provisioning::{AccountRecord, PersonAddressInput};
use crate::modules::students::domain::{
    CreateStudentInput, CreateStudentWithRelationsInput, EnrollExistingAccountInput,
    EnrollExistingAccountResultDto, EnrollParentInput, EnrollProfileInput, FamilyStatus,
    MyClassroomDto, MySemesterDto, ParentContactDto, ParentWithRelationInput, SaveNisRequest,
    StudentByUserDto, StudentCreatedDto, StudentDirectoryItemDto, StudentDto,
    StudentEnrollmentClassroomDto, StudentEnrollmentItemDto, StudentGradeDto, StudentIdsInput,
    StudentNisInput, StudentOptionDto, StudentPersonalDataDto, StudentPersonalDataPartyDto,
    StudentPublicSummaryDto, StudentSortKey, StudentStatus, StudentUserDto, StudentUserProfileDto,
    UpdateStudentInput,
};
use crate::modules::students::import_export_dto::{
    BulkImportResolveAction, BulkImportRowResultDto, BulkImportRowStatus, BulkImportStudentRowDto,
    BulkImportStudentsResponseDto, ResolveBulkImportConflictDto, ResolveBulkImportConflictsDto,
    ResolveBulkImportErrorDto, ResolveBulkImportResponseDto,
};
use crate::state::StudentState;
use service_kit::gender::UserGender;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud_handlers::handle_list_students,
        options::handle_student_options,
        options::handle_by_user_ids,
        me_handlers::handle_get_my_student,
        me_handlers::handle_get_my_classroom,
        crud_handlers::handle_get_student,
        crud_handlers::handle_create_student,
        lifecycle_handlers::handle_create_with_relations,
        lifecycle_handlers::handle_enroll_student,
        lifecycle_handlers::handle_save_nis,
        crud_handlers::handle_update_student,
        crud_handlers::handle_delete_student,
        lifecycle_handlers::handle_toggle_active,
        import_export_handlers::handle_export_students,
        import_export_handlers::handle_import_template,
        import_export_handlers::handle_bulk_import,
        import_export_handlers::handle_resolve_bulk_import,
        internal_handlers::handle_public_summary,
        internal_handlers::handle_directory,
        internal_handlers::handle_by_ids,
        internal_handlers::handle_personal_data_by_ids,
        internal_handlers::handle_by_user,
    ),
    components(schemas(
        StudentStatus,
        FamilyStatus,
        UserGender,
        StudentSortKey,
        StudentUserProfileDto,
        StudentUserDto,
        StudentGradeDto,
        StudentEnrollmentClassroomDto,
        StudentEnrollmentItemDto,
        StudentDto,
        StudentCreatedDto,
        StudentOptionDto,
        EnrollExistingAccountResultDto,
        MyClassroomDto,
        CreateStudentInput,
        ParentWithRelationInput,
        CreateStudentWithRelationsInput,
        EnrollProfileInput,
        EnrollParentInput,
        EnrollExistingAccountInput,
        UpdateStudentInput,
        StudentNisInput,
        SaveNisRequest,
        StudentIdsInput,
        StudentDirectoryItemDto,
        StudentByUserDto,
        StudentPublicSummaryDto,
        StudentPersonalDataPartyDto,
        ParentContactDto,
        StudentPersonalDataDto,
        AccountRecord,
        PersonAddressInput,
        MySemesterDto,
        ContextProfileName,
        ContextUserRef,
        ContextEmployeeRef,
        ContextStudentRef,
        ContextAcademicYearRef,
        ContextGradeRef,
        ContextSemesterRef,
        ContextClassroomRef,
        ContextSupervisorItem,
        ContextClassroomItem,
        ContextStructureItem,
        ContextSubjectRef,
        ContextTeachingAssignment,
        BulkImportRowStatus,
        BulkImportStudentRowDto,
        BulkImportRowResultDto,
        BulkImportStudentsResponseDto,
        BulkImportResolveAction,
        ResolveBulkImportConflictDto,
        ResolveBulkImportConflictsDto,
        ResolveBulkImportErrorDto,
        ResolveBulkImportResponseDto,
    ))
)]
pub struct StudentsApi;

pub(crate) fn router() -> Router<StudentState> {
    public_router().merge(internal_router())
}

pub(crate) fn upload_router() -> Router<StudentState> {
    Router::new().route(
        "/students/bulk-import",
        post(import_export_handlers::handle_bulk_import),
    )
}

pub(crate) fn bulk_router() -> Router<StudentState> {
    Router::new()
        .route(
            "/students/export",
            get(import_export_handlers::handle_export_students),
        )
        .route(
            "/students/bulk-import/resolve",
            post(import_export_handlers::handle_resolve_bulk_import),
        )
}

fn public_router() -> Router<StudentState> {
    Router::new()
        .route(
            "/students",
            get(crud_handlers::handle_list_students).post(crud_handlers::handle_create_student),
        )
        .route("/students/options", get(options::handle_student_options))
        .route("/students/me", get(me_handlers::handle_get_my_student))
        .route(
            "/students/me/classroom",
            get(me_handlers::handle_get_my_classroom),
        )
        .route(
            "/students/with-relations",
            post(lifecycle_handlers::handle_create_with_relations),
        )
        .route(
            "/students/enroll",
            post(lifecycle_handlers::handle_enroll_student),
        )
        .route("/students/nis", put(lifecycle_handlers::handle_save_nis))
        .route(
            "/students/import-template",
            get(import_export_handlers::handle_import_template),
        )
        .route(
            "/students/{id}",
            get(crud_handlers::handle_get_student)
                .patch(crud_handlers::handle_update_student)
                .delete(crud_handlers::handle_delete_student),
        )
        .route(
            "/students/{id}/toggle-active",
            patch(lifecycle_handlers::handle_toggle_active),
        )
}

fn internal_router() -> Router<StudentState> {
    Router::new()
        .route(
            "/students/public-summary",
            get(internal_handlers::handle_public_summary),
        )
        .route(
            "/students/directory",
            get(internal_handlers::handle_directory),
        )
        .route("/students/by-ids", post(internal_handlers::handle_by_ids))
        .route("/students/by-user-ids", post(options::handle_by_user_ids))
        .route(
            "/students/personal-data/by-ids",
            post(internal_handlers::handle_personal_data_by_ids),
        )
        .route(
            "/students/by-user/{userId}",
            get(internal_handlers::handle_by_user),
        )
}
