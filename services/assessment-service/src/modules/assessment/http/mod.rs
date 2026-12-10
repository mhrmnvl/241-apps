mod dtos;
mod exam_adjustments;
mod exam_import;
mod items;
mod query;
mod scores;
mod scores_bulk;
mod weights;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use self::dtos::{
    BulkStudentScoreRecordRequest, BulkUpsertStudentScoreRequest, CreateAssessmentItemRequest,
    CreateStudentScoreRequest, ExamAdjustmentType, ExamItemImportRequest,
    ExamScoreAdjustmentInputRequest, ReplaceAssessmentWeightsRequest,
    SaveExamScoreAdjustmentsRequest, UpdateAssessmentItemRequest, UpdateStudentScoreRequest,
};
use crate::modules::assessment::models_items::{
    AssessmentClassroomRefDto, AssessmentEmployeeRefDto, AssessmentItemCountDto, AssessmentItemDto,
    AssessmentSubjectRefDto, AssessmentTeachingAssignmentRefDto, AssessmentUserProfileRefDto,
    AssessmentUserRefDto, AssessmentWeightDto,
};
use crate::modules::assessment::models_scores::{
    ExamImportRowDto, ExamItemImportPreviewDto, ExamItemImportResultDto, ExamItemImportTitlesDto,
    ExamScoreAdjustmentRowDto, ExamScoreAdjustmentsDto, RosterAssessmentItemDto,
    StudentScoreAssessmentItemDto, StudentScoreBulkResultDto, StudentScoreDto,
    StudentScoreEnrollmentDto, StudentScoreRosterDto, StudentScoreRosterItemDto,
    StudentScoreStudentRefDto,
};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        items::handle_list_items,
        items::handle_create_item,
        items::handle_get_item,
        items::handle_update_item,
        items::handle_delete_item,
        weights::handle_get_weights,
        weights::handle_replace_weights,
        scores::handle_list_scores,
        scores::handle_create_score,
        scores::handle_list_my_scores,
        scores::handle_get_roster,
        scores::handle_get_score,
        scores::handle_update_score,
        scores::handle_delete_score,
        scores_bulk::handle_bulk_upsert,
        scores_bulk::handle_bulk_upsert_assigned,
        exam_import::handle_list_titles,
        exam_import::handle_preview_import,
        exam_import::handle_apply_import,
        exam_adjustments::handle_list_adjustments,
        exam_adjustments::handle_save_adjustments,
    ),
    components(schemas(
        AssessmentType,
        AssessmentSubjectRefDto,
        AssessmentClassroomRefDto,
        AssessmentUserProfileRefDto,
        AssessmentUserRefDto,
        AssessmentEmployeeRefDto,
        AssessmentTeachingAssignmentRefDto,
        AssessmentItemCountDto,
        AssessmentItemDto,
        AssessmentWeightDto,
        CreateAssessmentItemRequest,
        UpdateAssessmentItemRequest,
        dtos::AssessmentWeightRecordRequest,
        ReplaceAssessmentWeightsRequest,
        StudentScoreAssessmentItemDto,
        StudentScoreStudentRefDto,
        StudentScoreEnrollmentDto,
        StudentScoreDto,
        RosterAssessmentItemDto,
        StudentScoreRosterItemDto,
        StudentScoreRosterDto,
        StudentScoreBulkResultDto,
        CreateStudentScoreRequest,
        UpdateStudentScoreRequest,
        BulkStudentScoreRecordRequest,
        BulkUpsertStudentScoreRequest,
        ExamItemImportRequest,
        ExamItemImportTitlesDto,
        ExamImportRowDto,
        ExamItemImportPreviewDto,
        ExamItemImportResultDto,
        ExamScoreAdjustmentRowDto,
        ExamScoreAdjustmentsDto,
        ExamAdjustmentType,
        ExamScoreAdjustmentInputRequest,
        SaveExamScoreAdjustmentsRequest,
    ))
)]
pub(crate) struct AssessmentApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/assessment-items",
            get(items::handle_list_items).post(items::handle_create_item),
        )
        .route(
            "/assessment-items/{id}",
            get(items::handle_get_item)
                .patch(items::handle_update_item)
                .delete(items::handle_delete_item),
        )
        .route(
            "/assessment-weights",
            get(weights::handle_get_weights).put(weights::handle_replace_weights),
        )
        .route(
            "/student-scores",
            get(scores::handle_list_scores).post(scores::handle_create_score),
        )
        .route("/student-scores/me", get(scores::handle_list_my_scores))
        .route("/student-scores/roster", get(scores::handle_get_roster))
        .route(
            "/student-scores/{id}",
            get(scores::handle_get_score)
                .patch(scores::handle_update_score)
                .delete(scores::handle_delete_score),
        )
        .route(
            "/exam-item-imports/titles",
            get(exam_import::handle_list_titles),
        )
        .route(
            "/exam-scores/adjustments",
            get(exam_adjustments::handle_list_adjustments),
        )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/student-scores/bulk",
            post(scores_bulk::handle_bulk_upsert),
        )
        .route(
            "/student-scores/assigned/bulk",
            post(scores_bulk::handle_bulk_upsert_assigned),
        )
        .route(
            "/exam-item-imports/preview",
            post(exam_import::handle_preview_import),
        )
        .route(
            "/exam-item-imports/apply",
            post(exam_import::handle_apply_import),
        )
        .route(
            "/exam-scores/adjustments",
            put(exam_adjustments::handle_save_adjustments),
        )
}
