pub(crate) mod calendar_types;
pub(crate) mod semester_types;
pub(crate) mod simple_lists;

pub(crate) use semester_types::domain::SemesterTypeCode;

use axum::Router;
use utoipa::OpenApi;

use crate::state::AcademicState;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .merge(calendar_types::router())
        .merge(semester_types::router())
        .merge(simple_lists::router())
}

pub(crate) fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(calendar_types::CalendarTypesApi::openapi());
    doc.merge(semester_types::SemesterTypesApi::openapi());
    simple_lists::openapi::merge_openapi(doc);
}
