mod query;
mod read;
mod write;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::report_cards::dto::{
    BulkGenerateReportCardDto, MyLearningSummaryDto, PublishClassReportCardDto,
    ReportCardAttendanceDto, ReportCardAverageDto, ReportCardDetailDto, ReportCardDto,
    ReportCardSubjectDto, UnpublishClassReportCardDto,
};
use crate::modules::report_cards::dtos_enrollment::{
    BulkClassroomReportCardRequest, EnrollmentIdsRequest, GenerateReportCardRequest,
    ReportCardEnrollmentClassroomDto, ReportCardEnrollmentDto, ReportCardEnrollmentProfileDto,
    ReportCardEnrollmentSemesterDto, ReportCardEnrollmentStudentDto, ReportCardEnrollmentUserDto,
    ReportCardListMeta, ReportCardNamedRefDto, ReportCardPaginatedResponse, ReportCardSummaryDto,
    UpdateReportCardRequest,
};
use crate::shared::report_card_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, PrintedExtracurricularDto,
    PrintedPersonalityDto,
};
use crate::shared::types::{CocurricularLevel, PredicateLetter};
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        read::handle_averages,
        read::handle_list,
        read::handle_list_mine,
        read::handle_my_learning_summary,
        read::handle_my_detail,
        read::handle_detail,
        read::handle_get_by_id,
        write::handle_generate,
        write::handle_bulk_generate,
        write::handle_update,
        write::handle_toggle_publish,
        write::handle_publish_bulk,
        write::handle_unpublish_bulk,
        write::handle_delete,
    ),
    components(schemas(
        PredicateLetter,
        EnrollmentIdsRequest,
        GenerateReportCardRequest,
        UpdateReportCardRequest,
        BulkClassroomReportCardRequest,
        ReportCardAverageDto,
        ReportCardSubjectDto,
        ReportCardEnrollmentProfileDto,
        ReportCardEnrollmentUserDto,
        ReportCardEnrollmentStudentDto,
        ReportCardEnrollmentClassroomDto,
        ReportCardNamedRefDto,
        ReportCardEnrollmentSemesterDto,
        ReportCardEnrollmentDto,
        ReportCardSummaryDto,
        ReportCardListMeta,
        ReportCardPaginatedResponse,
        ReportCardDto,
        ReportCardAttendanceDto,
        CocurricularLevel,
        PrintedAbsenceDto,
        PrintedPersonalityDto,
        PrintedExtracurricularDto,
        PrintedCocurricularDto,
        PrintedAchievementDto,
        ReportCardDetailDto,
        MyLearningSummaryDto,
        BulkGenerateReportCardDto,
        PublishClassReportCardDto,
        UnpublishClassReportCardDto,
    ))
)]
pub(crate) struct ReportCardsApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route("/report-cards/averages", post(read::handle_averages))
        .route("/student-report-cards", get(read::handle_list))
        .route("/student-report-cards/me", get(read::handle_list_mine))
        .route(
            "/student-report-cards/me/learning-summary",
            get(read::handle_my_learning_summary),
        )
        .route(
            "/student-report-cards/me/{id}/detail",
            get(read::handle_my_detail),
        )
        .route(
            "/student-report-cards/{id}/detail",
            get(read::handle_detail),
        )
        .route(
            "/student-report-cards/{id}",
            get(read::handle_get_by_id)
                .patch(write::handle_update)
                .delete(write::handle_delete),
        )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/student-report-cards/generate",
            post(write::handle_generate),
        )
        .route(
            "/student-report-cards/generate/bulk",
            post(write::handle_bulk_generate),
        )
        .route(
            "/student-report-cards/publish/bulk",
            post(write::handle_publish_bulk),
        )
        .route(
            "/student-report-cards/unpublish/bulk",
            post(write::handle_unpublish_bulk),
        )
        .route(
            "/student-report-cards/{id}/publish",
            patch(write::handle_toggle_publish),
        )
}
