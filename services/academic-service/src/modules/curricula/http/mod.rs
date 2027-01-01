mod curricula;
mod dto;
mod internal;
mod subjects;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    BulkUpdateCurriculumSubjectsRequest, BulkUpdateCurriculumSubjectsResultDto,
    CreateCurriculumInput, CreateCurriculumSubjectInput, CurriculumAcademicYearRefDto,
    CurriculumCountDto, CurriculumDetailDto, CurriculumDto, CurriculumRefDto,
    CurriculumSubjectChange, CurriculumSubjectDto, CurriculumSubjectRefDto,
    CurriculumSubjectSummaryDto, PassingScoreQuery, ResolvedPassingScoreDto, UpdateCurriculumInput,
    UpdateCurriculumSubjectInput,
};
use crate::modules::curricula::http::dto::PassingScoresRequest;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        curricula::handle_list_curricula,
        curricula::handle_get_curriculum,
        curricula::handle_create_curriculum,
        curricula::handle_update_curriculum,
        curricula::handle_delete_curriculum,
        subjects::handle_list_curriculum_subjects,
        subjects::handle_get_curriculum_subject,
        subjects::handle_create_curriculum_subject,
        subjects::handle_bulk_create_curriculum_subjects,
        subjects::handle_bulk_update_curriculum_subjects,
        subjects::handle_update_curriculum_subject,
        subjects::handle_delete_curriculum_subject,
        internal::handle_passing_scores,
    ),
    components(schemas(
        CurriculumAcademicYearRefDto,
        CurriculumCountDto,
        CurriculumDto,
        CurriculumDetailDto,
        CurriculumRefDto,
        CurriculumSubjectRefDto,
        CurriculumSubjectSummaryDto,
        CurriculumSubjectDto,
        CreateCurriculumInput,
        UpdateCurriculumInput,
        CreateCurriculumSubjectInput,
        UpdateCurriculumSubjectInput,
        BulkCreateCurriculumSubjectsInput,
        BulkCreateCurriculumSubjectsResultDto,
        BulkUpdateCurriculumSubjectsRequest,
        BulkUpdateCurriculumSubjectsResultDto,
        CurriculumSubjectChange,
        PassingScoreQuery,
        PassingScoresRequest,
        ResolvedPassingScoreDto,
    ))
)]
pub(crate) struct CurriculaApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/curricula",
            get(curricula::handle_list_curricula).post(curricula::handle_create_curriculum),
        )
        .route(
            "/curricula/{id}",
            get(curricula::handle_get_curriculum)
                .patch(curricula::handle_update_curriculum)
                .delete(curricula::handle_delete_curriculum),
        )
        .route(
            "/curriculum-subjects",
            get(subjects::handle_list_curriculum_subjects)
                .post(subjects::handle_create_curriculum_subject),
        )
        .route(
            "/curriculum-subjects/bulk",
            post(subjects::handle_bulk_create_curriculum_subjects)
                .patch(subjects::handle_bulk_update_curriculum_subjects),
        )
        .route(
            "/curriculum-subjects/passing-scores",
            post(internal::handle_passing_scores),
        )
        .route(
            "/curriculum-subjects/{id}",
            get(subjects::handle_get_curriculum_subject)
                .patch(subjects::handle_update_curriculum_subject)
                .delete(subjects::handle_delete_curriculum_subject),
        )
}
