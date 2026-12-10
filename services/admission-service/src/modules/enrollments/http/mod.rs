mod handlers_actions;
mod handlers_queue;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::enrollments::domain::dto::{
    EnrollmentCountsDto, EnrollmentMetaDto, EnrollmentRowDto, EnrollmentTab, EnrollmentYearDto,
    PlacementDto, ProcessEnrollmentItemDto, ProcessEnrollmentOutcome, ProcessEnrollmentsDto,
    ProcessEnrollmentsRequest, ProcessNisnInput, SetPlacementRequest,
};
use crate::modules::enrollments::domain::dto_nis::{
    ComposeNisRequest, LockNisRequest, NisComposeDto, NisFailureDto, NisLockDto, NisPreviewDto,
    NisPreviewRowDto, NisSkippedDto,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers_queue::handle_get_queue,
        handlers_queue::handle_preview_nis,
        handlers_actions::handle_compose_nis,
        handlers_queue::handle_lock_nis,
        handlers_actions::handle_process_enrollments,
        handlers_actions::handle_set_placement
    ),
    components(schemas(
        EnrollmentTab,
        EnrollmentRowDto,
        EnrollmentCountsDto,
        EnrollmentYearDto,
        EnrollmentMetaDto,
        NisPreviewRowDto,
        NisSkippedDto,
        NisPreviewDto,
        ComposeNisRequest,
        NisFailureDto,
        NisComposeDto,
        LockNisRequest,
        NisLockDto,
        ProcessNisnInput,
        ProcessEnrollmentsRequest,
        ProcessEnrollmentOutcome,
        ProcessEnrollmentItemDto,
        ProcessEnrollmentsDto,
        SetPlacementRequest,
        PlacementDto
    ))
)]
pub(crate) struct EnrollmentsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/enrollments",
            get(handlers_queue::handle_get_queue),
        )
        .route(
            "/admissions/enrollments/nis-preview",
            get(handlers_queue::handle_preview_nis),
        )
        .route(
            "/admissions/enrollments/nis-lock",
            post(handlers_queue::handle_lock_nis),
        )
        .route(
            "/admissions/enrollments/{applicationId}/placement",
            patch(handlers_actions::handle_set_placement),
        )
}

pub(super) fn bulk_router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/enrollments/nis",
            post(handlers_actions::handle_compose_nis),
        )
        .route(
            "/admissions/enrollments/process",
            post(handlers_actions::handle_process_enrollments),
        )
}
