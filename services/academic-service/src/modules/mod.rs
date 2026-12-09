pub(crate) mod academic_settings;
pub(crate) mod academic_years;
pub(crate) mod classrooms;
pub(crate) mod grades;
pub(crate) mod reference_data;
pub(crate) mod semesters;

use axum::Router;
use utoipa::OpenApi;

use crate::state::AcademicState;

pub fn router() -> Router<AcademicState> {
    Router::new()
        .merge(academic_settings::router())
        .merge(academic_years::router())
        .merge(semesters::router())
        .merge(grades::router())
        .merge(reference_data::router())
        .merge(classrooms::router())
}

pub fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(academic_settings::AcademicSettingsApi::openapi());
    doc.merge(academic_years::AcademicYearsApi::openapi());
    doc.merge(semesters::SemestersApi::openapi());
    doc.merge(grades::GradesApi::openapi());
    reference_data::merge_openapi(doc);
    doc.merge(classrooms::ClassroomsApi::openapi());
}
