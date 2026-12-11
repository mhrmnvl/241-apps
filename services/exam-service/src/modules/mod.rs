pub mod exam_activities;
pub mod exam_files;
pub mod exam_grading;
pub mod exam_offline;
pub mod exam_packages;
pub mod exam_rooms;
pub mod exam_schedules;
pub mod exam_sessions;
pub mod question_imports;
pub mod questions;
pub mod seb;

use axum::Router;
use utoipa::OpenApi as _;

use crate::state::ExamState;

pub(crate) fn public_router() -> Router<ExamState> {
    seb::public_router()
}

pub(crate) fn standard_router() -> Router<ExamState> {
    Router::new()
        .merge(exam_files::router())
        .merge(seb::router())
        .merge(questions::router())
        .merge(exam_packages::router())
        .merge(exam_activities::router())
        .merge(exam_schedules::router())
        .merge(exam_rooms::events_router())
        .merge(exam_rooms::rooms_router())
        .merge(exam_rooms::participant_numbers_router())
        .merge(exam_sessions::router())
        .merge(exam_grading::router())
        .merge(exam_offline::router())
}

pub(crate) fn sync_bulk_router() -> Router<ExamState> {
    Router::new()
        .merge(exam_packages::bulk_router())
        .merge(question_imports::bulk_router())
        .merge(exam_activities::bulk_router())
        .merge(exam_rooms::bulk_router())
        .merge(exam_sessions::bulk_router())
        .merge(exam_grading::bulk_router())
        .merge(exam_offline::bulk_router())
}

pub(crate) fn upload_1mb_router() -> Router<ExamState> {
    Router::new()
        .merge(seb::upload_router())
        .merge(exam_offline::upload_router())
}

pub(crate) fn upload_2mb_router() -> Router<ExamState> {
    exam_files::upload_router()
}

pub(crate) fn upload_10mb_router() -> Router<ExamState> {
    Router::new()
        .merge(question_imports::upload_router())
        .merge(exam_rooms::upload_10mb_router())
}

pub(crate) fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(exam_files::ExamFilesApi::openapi());
    doc.merge(seb::SebApi::openapi());
    doc.merge(questions::QuestionsApi::openapi());
    doc.merge(exam_packages::ExamPackagesApi::openapi());
    doc.merge(question_imports::QuestionImportsApi::openapi());
    doc.merge(exam_activities::ExamActivitiesApi::openapi());
    doc.merge(exam_schedules::ExamSchedulesApi::openapi());
    doc.merge(exam_rooms::ExamRoomsApi::openapi());
    doc.merge(exam_sessions::ExamSessionsApi::openapi());
    doc.merge(exam_grading::ExamGradingApi::openapi());
    doc.merge(exam_offline::ExamOfflineApi::openapi());
}
