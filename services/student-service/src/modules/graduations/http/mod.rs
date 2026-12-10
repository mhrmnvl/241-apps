pub(crate) mod cohort_handlers;
pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::graduations::domain::{
    BulkGraduateInput, BulkGraduationHeldStudentInput, BulkGraduationResultDto,
    BulkGraduationStudentInput, CreateStudentGraduationInput, GraduationCandidateDto,
    GraduationCandidateListDto, GraduationHoldDto, GraduationPreviousHoldDto, GraduationStudentDto,
    GraduationStudentProfileDto, GraduationStudentUserDto, GraduationYearDto, StudentGraduationDto,
    UpdateStudentGraduationInput,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        cohort_handlers::handle_list_candidates,
        cohort_handlers::handle_list_holds,
        cohort_handlers::handle_bulk_graduate,
        handlers::handle_list_graduations,
        handlers::handle_get_graduation,
        handlers::handle_create_graduation,
        handlers::handle_update_graduation,
        handlers::handle_delete_graduation,
    ),
    components(schemas(
        GraduationYearDto,
        GraduationPreviousHoldDto,
        GraduationCandidateDto,
        GraduationCandidateListDto,
        GraduationHoldDto,
        BulkGraduationResultDto,
        GraduationStudentProfileDto,
        GraduationStudentUserDto,
        GraduationStudentDto,
        StudentGraduationDto,
        CreateStudentGraduationInput,
        UpdateStudentGraduationInput,
        BulkGraduationStudentInput,
        BulkGraduationHeldStudentInput,
        BulkGraduateInput,
    ))
)]
pub struct GraduationsApi;

pub(crate) fn router() -> Router<StudentState> {
    Router::new()
        .route(
            "/student-graduations/candidates",
            get(cohort_handlers::handle_list_candidates),
        )
        .route(
            "/student-graduations/holds",
            get(cohort_handlers::handle_list_holds),
        )
        .route(
            "/student-graduations",
            get(handlers::handle_list_graduations).post(handlers::handle_create_graduation),
        )
        .route(
            "/student-graduations/{id}",
            get(handlers::handle_get_graduation)
                .patch(handlers::handle_update_graduation)
                .delete(handlers::handle_delete_graduation),
        )
}

pub(crate) fn bulk_router() -> Router<StudentState> {
    Router::new().route(
        "/student-graduations/bulk",
        post(cohort_handlers::handle_bulk_graduate),
    )
}
