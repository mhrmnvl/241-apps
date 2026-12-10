pub(crate) mod assessment;
pub(crate) mod attendance;
pub(crate) mod cocurricular;
pub(crate) mod exam_scores;
pub(crate) mod extracurricular;
pub(crate) mod homeroom;

use axum::Router;
use utoipa::OpenApi as _;

use crate::state::AssessmentState;

pub(crate) fn standard_router() -> Router<AssessmentState> {
    Router::new()
        .merge(assessment::router())
        .merge(attendance::router())
        .merge(exam_scores::router())
        .merge(extracurricular::router())
        .merge(cocurricular::router())
        .merge(homeroom::router())
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .merge(assessment::bulk_router())
        .merge(attendance::bulk_router())
        .merge(extracurricular::bulk_router())
        .merge(cocurricular::bulk_router())
        .merge(homeroom::bulk_router())
}

pub(crate) fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(assessment::AssessmentApi::openapi());
    doc.merge(attendance::AttendanceApi::openapi());
    doc.merge(exam_scores::ExamScoresApi::openapi());
    doc.merge(extracurricular::ExtracurricularApi::openapi());
    doc.merge(cocurricular::CocurricularApi::openapi());
    doc.merge(homeroom::HomeroomApi::openapi());
}
