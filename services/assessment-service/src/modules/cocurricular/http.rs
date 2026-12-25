use axum::Router;
use axum::routing::{get, patch, post, put};
use utoipa::OpenApi;

use super::dtos::{
    CocurricularActivityDto, CocurricularClassroomDto, CocurricularDetailDto,
    CocurricularDimensionDto, CocurricularLevelInput, CocurricularStudentDto,
    CreateCocurricularActivityRequest, SaveCocurricularScoresRequest,
    SetCocurricularTeachersRequest, UpdateCocurricularActivityRequest,
};
use super::{http_activities, http_handlers};
use crate::shared::types::CocurricularLevel;
use crate::shared::unsent_scores::SubmissionStatus;
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        http_handlers::handle_dimensions,
        http_handlers::handle_classrooms,
        http_handlers::handle_detail,
        http_activities::handle_create_activity,
        http_activities::handle_update_activity,
        http_activities::handle_delete_activity,
        http_activities::handle_save_scores,
        http_activities::handle_submit_activity,
        http_activities::handle_submit_classroom,
        http_handlers::handle_list_teachers,
        http_handlers::handle_set_teachers,
    ),
    components(schemas(
        CocurricularLevel,
        CocurricularDimensionDto,
        CocurricularClassroomDto,
        SubmissionStatus,
        CocurricularActivityDto,
        CocurricularStudentDto,
        CocurricularDetailDto,
        CreateCocurricularActivityRequest,
        UpdateCocurricularActivityRequest,
        CocurricularLevelInput,
        SaveCocurricularScoresRequest,
        SetCocurricularTeachersRequest,
    ))
)]
pub(crate) struct CocurricularApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/cocurricular-scores/dimensions",
            get(http_handlers::handle_dimensions),
        )
        .route(
            "/cocurricular-scores/classrooms",
            get(http_handlers::handle_classrooms),
        )
        .route(
            "/cocurricular-scores/classrooms/{classroomId}",
            get(http_handlers::handle_detail),
        )
        .route(
            "/cocurricular-scores/classrooms/{classroomId}/activities",
            post(http_activities::handle_create_activity),
        )
        .route(
            "/cocurricular-scores/activities/{id}",
            patch(http_activities::handle_update_activity)
                .delete(http_activities::handle_delete_activity),
        )
        .route(
            "/cocurricular-scores/activities/{id}/submit",
            post(http_activities::handle_submit_activity),
        )
        .route(
            "/cocurricular-scores/classrooms/{classroomId}/submit",
            post(http_activities::handle_submit_classroom),
        )
        .route(
            "/cocurricular-scores/classrooms/{classroomId}/teachers",
            get(http_handlers::handle_list_teachers).put(http_handlers::handle_set_teachers),
        )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new().route(
        "/cocurricular-scores/activities/{id}/scores",
        put(http_activities::handle_save_scores),
    )
}
