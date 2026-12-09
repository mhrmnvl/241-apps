pub(crate) mod dto;
pub(crate) mod handlers;
pub(crate) mod internal_count_handlers;
pub(crate) mod internal_handlers;
pub(crate) mod lifecycle_handlers;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::enrollments::domain::{
    ActiveEnrollmentSummaryDto, BulkCreateEnrollmentInput, BulkCreateResultDto,
    BulkTransferEnrollmentInput, BulkTransferItemResultDto, BulkTransferResultDto,
    ClassroomCountDto, CountByClassroomsInput, CountBySemestersInput, CreateEnrollmentInput,
    DropEnrollmentInput, EnrollmentClassroomDto, EnrollmentClassroomGradeDto, EnrollmentCountDto,
    EnrollmentDto, EnrollmentIdsInput, EnrollmentSemesterAcademicYearDto, EnrollmentSemesterDto,
    EnrollmentSemesterTypeDto, EnrollmentStatus, EnrollmentStudentDto, EnrollmentStudentProfileDto,
    EnrollmentStudentUserDto, RolloverEnrollmentsInput, RolloverResultDto, SearchEnrollmentsInput,
    SemesterCountDto, TransferEnrollmentInput, UpdateEnrollmentInput,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_enrollments,
        handlers::handle_get_enrollment,
        handlers::handle_create_enrollment,
        handlers::handle_bulk_create_enrollments,
        handlers::handle_update_enrollment,
        lifecycle_handlers::handle_transfer_enrollment,
        lifecycle_handlers::handle_bulk_transfer_enrollments,
        lifecycle_handlers::handle_drop_enrollment,
        handlers::handle_delete_enrollment,
        internal_handlers::handle_search_enrollments,
        internal_count_handlers::handle_count_by_classrooms,
        internal_count_handlers::handle_count_by_semesters,
        internal_handlers::handle_get_active_enrollment,
        internal_handlers::handle_get_enrollment_summary,
        internal_handlers::handle_list_by_classroom,
        internal_handlers::handle_list_by_ids,
        internal_handlers::handle_rollover_enrollments,
        internal_count_handlers::handle_count_active,
        internal_count_handlers::handle_count_by_classroom,
        internal_count_handlers::handle_count_by_semester,
    ),
    components(schemas(
        EnrollmentStatus,
        EnrollmentStudentProfileDto,
        EnrollmentStudentUserDto,
        EnrollmentStudentDto,
        EnrollmentClassroomGradeDto,
        EnrollmentClassroomDto,
        EnrollmentSemesterTypeDto,
        EnrollmentSemesterAcademicYearDto,
        EnrollmentSemesterDto,
        EnrollmentDto,
        ActiveEnrollmentSummaryDto,
        CreateEnrollmentInput,
        BulkCreateEnrollmentInput,
        UpdateEnrollmentInput,
        TransferEnrollmentInput,
        BulkTransferEnrollmentInput,
        DropEnrollmentInput,
        BulkCreateResultDto,
        BulkTransferItemResultDto,
        BulkTransferResultDto,
        SearchEnrollmentsInput,
        CountByClassroomsInput,
        CountBySemestersInput,
        EnrollmentIdsInput,
        RolloverEnrollmentsInput,
        ClassroomCountDto,
        SemesterCountDto,
        EnrollmentCountDto,
        RolloverResultDto,
    ))
)]
pub struct EnrollmentsApi;

pub(crate) fn router() -> Router<StudentState> {
    public_router().merge(internal_router())
}

fn public_router() -> Router<StudentState> {
    Router::new()
        .route(
            "/student-enrollments",
            get(handlers::handle_list_enrollments).post(handlers::handle_create_enrollment),
        )
        .route(
            "/student-enrollments/bulk",
            post(handlers::handle_bulk_create_enrollments),
        )
        .route(
            "/student-enrollments/bulk-transfer",
            post(lifecycle_handlers::handle_bulk_transfer_enrollments),
        )
        .route(
            "/student-enrollments/{id}",
            get(handlers::handle_get_enrollment)
                .patch(handlers::handle_update_enrollment)
                .delete(handlers::handle_delete_enrollment),
        )
        .route(
            "/student-enrollments/{id}/transfer",
            patch(lifecycle_handlers::handle_transfer_enrollment),
        )
        .route(
            "/student-enrollments/{id}/drop",
            patch(lifecycle_handlers::handle_drop_enrollment),
        )
}

fn internal_router() -> Router<StudentState> {
    Router::new()
        .route(
            "/student-enrollments/search",
            post(internal_handlers::handle_search_enrollments),
        )
        .route(
            "/student-enrollments/count-by-classrooms",
            post(internal_count_handlers::handle_count_by_classrooms),
        )
        .route(
            "/student-enrollments/count-by-semesters",
            post(internal_count_handlers::handle_count_by_semesters),
        )
        .route(
            "/student-enrollments/active/{studentId}",
            get(internal_handlers::handle_get_active_enrollment),
        )
        .route(
            "/student-enrollments/summary/{id}",
            get(internal_handlers::handle_get_enrollment_summary),
        )
        .route(
            "/student-enrollments/by-classroom/{classroomId}",
            get(internal_handlers::handle_list_by_classroom),
        )
        .route(
            "/student-enrollments/by-ids",
            post(internal_handlers::handle_list_by_ids),
        )
        .route(
            "/student-enrollments/count-active",
            post(internal_count_handlers::handle_count_active),
        )
        .route(
            "/student-enrollments/count-by-classroom/{classroomId}",
            get(internal_count_handlers::handle_count_by_classroom),
        )
        .route(
            "/student-enrollments/count-by-semester/{semesterId}",
            get(internal_count_handlers::handle_count_by_semester),
        )
}

pub(crate) fn bulk_router() -> Router<StudentState> {
    Router::new().route(
        "/student-enrollments/rollover",
        post(internal_handlers::handle_rollover_enrollments),
    )
}
