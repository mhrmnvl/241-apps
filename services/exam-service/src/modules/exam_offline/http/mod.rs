mod scores;
mod sheets;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use crate::modules::exam_activities::ExamOfflineKind;
use crate::modules::exam_offline::domain::{
    OfflineImportSkipReason, OfflinePublicationStatus, OfflineStudentStatus,
};
use crate::modules::exam_offline::dtos::{
    OfflineImportForm, OfflineImportRejectionDto, OfflineImportResultDto, OfflineImportSkipDto,
    OfflinePublicationCountsDto, OfflineRosterRowDto, OfflineScheduleRowDto,
    RequestOfflinePublicationRequest, SaveOfflineScoreRequest,
};
use crate::state::ExamState;

pub(super) const READ_PERMS: &[&str] = &[
    "exam-grading.read",
    "exam-grading.read-all",
    "exam-grading.manage-all",
];
pub(super) const GRADE_PERMS: &[&str] = &["exam-grading.grade", "exam-grading.manage-all"];

#[derive(OpenApi)]
#[openapi(
    paths(
        scores::handle_list_schedules,
        scores::handle_get_roster,
        scores::handle_save_score,
        sheets::handle_import_scores,
        sheets::handle_download_sheet,
        scores::handle_request_publication
    ),
    components(schemas(
        ExamOfflineKind,
        OfflinePublicationStatus,
        OfflineStudentStatus,
        OfflineImportSkipReason,
        SaveOfflineScoreRequest,
        RequestOfflinePublicationRequest,
        OfflineImportForm,
        OfflineScheduleRowDto,
        OfflineRosterRowDto,
        OfflineImportRejectionDto,
        OfflineImportSkipDto,
        OfflineImportResultDto,
        OfflinePublicationCountsDto
    ))
)]
pub struct ExamOfflineApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-offline/schedules",
            get(scores::handle_list_schedules),
        )
        .route(
            "/exam-offline/schedules/{id}/roster",
            get(scores::handle_get_roster),
        )
        .route(
            "/exam-offline/schedules/{id}/students/{studentId}",
            put(scores::handle_save_score),
        )
        .route(
            "/exam-offline/schedules/{id}/publish",
            post(scores::handle_request_publication),
        )
}

pub fn bulk_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-offline/schedules/{id}/sheet",
        get(sheets::handle_download_sheet),
    )
}

pub fn upload_router() -> Router<ExamState> {
    Router::new().route(
        "/exam-offline/schedules/{id}/import",
        post(sheets::handle_import_scores),
    )
}
