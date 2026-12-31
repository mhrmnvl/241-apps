pub mod assessment;
pub(crate) mod attendance;
pub(crate) mod cocurricular;
pub(crate) mod dashboards;
pub(crate) mod empty_teaching_assignments;
pub(crate) mod exam_scores;
pub(crate) mod extracurricular;
pub(crate) mod homeroom;
pub(crate) mod persis_report;
pub mod rdm;
pub(crate) mod report_card_formats;
pub(crate) mod report_cards;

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
        .merge(dashboards::router())
        .merge(homeroom::router())
        .merge(persis_report::router())
        .merge(report_card_formats::router())
        .merge(rdm::router())
        .merge(report_cards::router())
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .merge(assessment::bulk_router())
        .merge(attendance::bulk_router())
        .merge(extracurricular::bulk_router())
        .merge(cocurricular::bulk_router())
        .merge(dashboards::bulk_router())
        .merge(empty_teaching_assignments::router())
        .merge(homeroom::bulk_router())
        .merge(persis_report::bulk_router())
        .merge(report_card_formats::bulk_router())
        .merge(rdm::bulk_router())
        .merge(report_cards::bulk_router())
}

pub(crate) fn upload_router() -> Router<AssessmentState> {
    Router::new().merge(rdm::upload_router())
}

pub(crate) fn package_router() -> Router<AssessmentState> {
    persis_report::package_router()
}

pub(crate) fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(assessment::AssessmentApi::openapi());
    doc.merge(attendance::AttendanceApi::openapi());
    doc.merge(exam_scores::ExamScoresApi::openapi());
    doc.merge(extracurricular::ExtracurricularApi::openapi());
    doc.merge(cocurricular::CocurricularApi::openapi());
    doc.merge(dashboards::DashboardsApi::openapi());
    doc.merge(empty_teaching_assignments::EmptyTeachingAssignmentsApi::openapi());
    doc.merge(homeroom::HomeroomApi::openapi());
    doc.merge(persis_report::PersisReportApi::openapi());
    doc.merge(report_card_formats::ReportCardFormatApi::openapi());
    doc.merge(rdm::RdmApi::openapi());
    doc.merge(report_cards::ReportCardsApi::openapi());
}
