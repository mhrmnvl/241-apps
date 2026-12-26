pub(super) mod final_scores;
pub(super) mod homeroom;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use crate::clients::academic_lookup::SupervisedClassroom;
use crate::modules::homeroom::dto::{
    HomeroomAchievementDto, HomeroomCocurricularDto, HomeroomDataDto, HomeroomExtracurricularDto,
    HomeroomStudentDto, HomeroomStudentInput, LedgerDto, LedgerStudentDto, LedgerSubjectDto,
    SaveHomeroomDataRequest, SaveHomeroomDataResponse,
};
use crate::modules::homeroom::dtos_final::{
    ClassFinalScoresDto, ClassroomLockResultDto, ClassroomUnlockResultDto, FinalScoreItemDto,
    FinalScoreStudentDto, FinalScoreSubjectDto, FinalScoreSubmissionDto, FinalScoreWeightsDto,
    ManualScoreInput, SaveManualScoresRequest, ScoreSubmissionResultDto, SubjectFinalScorePrintDto,
};
use crate::shared::report_card_types::PrintedAbsenceDto;
use crate::shared::types::{
    AssessmentType, CocurricularLevel, PredicateLetter, PrintSchoolHeader, PromotionStatus,
};
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        homeroom::handle_classrooms,
        homeroom::handle_get_data,
        homeroom::handle_save_data,
        homeroom::handle_ledger,
        homeroom::handle_lock,
        homeroom::handle_unlock,
        final_scores::handle_classrooms,
        final_scores::handle_for_classroom,
        final_scores::handle_for_subject,
        final_scores::handle_save_manual,
        final_scores::handle_submit,
    ),
    components(schemas(
        SupervisedClassroom,
        PrintSchoolHeader,
        AssessmentType,
        CocurricularLevel,
        PredicateLetter,
        PromotionStatus,
        HomeroomExtracurricularDto,
        HomeroomAchievementDto,
        HomeroomCocurricularDto,
        HomeroomStudentDto,
        HomeroomDataDto,
        HomeroomStudentInput,
        SaveHomeroomDataRequest,
        SaveHomeroomDataResponse,
        PrintedAbsenceDto,
        LedgerSubjectDto,
        LedgerStudentDto,
        LedgerDto,
        FinalScoreItemDto,
        FinalScoreWeightsDto,
        FinalScoreStudentDto,
        FinalScoreSubmissionDto,
        FinalScoreSubjectDto,
        ClassFinalScoresDto,
        SubjectFinalScorePrintDto,
        ManualScoreInput,
        SaveManualScoresRequest,
        ScoreSubmissionResultDto,
        ClassroomLockResultDto,
        ClassroomUnlockResultDto,
    ))
)]
pub(crate) struct HomeroomApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route("/homeroom/classrooms", get(homeroom::handle_classrooms))
        .route(
            "/final-scores/classrooms",
            get(final_scores::handle_classrooms),
        )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/homeroom/classrooms/{classroomId}/data",
            get(homeroom::handle_get_data).put(homeroom::handle_save_data),
        )
        .route(
            "/homeroom/classrooms/{classroomId}/ledger",
            get(homeroom::handle_ledger),
        )
        .route(
            "/homeroom/classrooms/{classroomId}/lock",
            post(homeroom::handle_lock),
        )
        .route(
            "/homeroom/classrooms/{classroomId}/unlock",
            post(homeroom::handle_unlock),
        )
        .route(
            "/final-scores/classrooms/{classroomId}",
            get(final_scores::handle_for_classroom),
        )
        .route(
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}",
            get(final_scores::handle_for_subject),
        )
        .route(
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/manual",
            put(final_scores::handle_save_manual),
        )
        .route(
            "/final-scores/classrooms/{classroomId}/subjects/{subjectId}/submissions",
            post(final_scores::handle_submit),
        )
}
