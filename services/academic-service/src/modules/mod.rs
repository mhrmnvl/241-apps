pub(crate) mod academic_public;
pub(crate) mod academic_settings;
pub(crate) mod academic_year_setups;
pub(crate) mod academic_years;
pub(crate) mod achievements;
pub(crate) mod calendars;
pub(crate) mod classrooms;
pub(crate) mod curricula;
pub(crate) mod extracurriculars;
pub(crate) mod grades;
pub(crate) mod reference_data;
pub(crate) mod schedules;
pub(crate) mod semester_rollovers;
pub(crate) mod semesters;
pub(crate) mod subject_groups;
pub(crate) mod subject_layouts;
pub(crate) mod subjects;
pub(crate) mod teaching_assignments;

use axum::Router;
use utoipa::OpenApi;

use crate::state::AcademicState;

pub fn router() -> Router<AcademicState> {
    Router::new()
        .merge(academic_public::router())
        .merge(academic_settings::router())
        .merge(academic_years::router())
        .merge(semesters::router())
        .merge(grades::router())
        .merge(reference_data::router())
        .merge(classrooms::router())
        .merge(subjects::router())
        .merge(subject_groups::router())
        .merge(subject_layouts::router())
        .merge(curricula::router())
        .merge(teaching_assignments::router())
        .merge(schedules::router())
        .merge(calendars::router())
        .merge(extracurriculars::router())
        .merge(achievements::router())
}

pub fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(academic_public::AcademicPublicApi::openapi());
    doc.merge(academic_settings::AcademicSettingsApi::openapi());
    doc.merge(academic_years::AcademicYearsApi::openapi());
    doc.merge(academic_year_setups::AcademicYearSetupsApi::openapi());
    doc.merge(semesters::SemestersApi::openapi());
    doc.merge(grades::GradesApi::openapi());
    reference_data::merge_openapi(doc);
    doc.merge(classrooms::ClassroomsApi::openapi());
    doc.merge(subjects::SubjectsApi::openapi());
    doc.merge(subject_groups::SubjectGroupsApi::openapi());
    doc.merge(subject_layouts::SubjectLayoutsApi::openapi());
    doc.merge(curricula::CurriculaApi::openapi());
    doc.merge(teaching_assignments::TeachingAssignmentsApi::openapi());
    doc.merge(schedules::SchedulesApi::openapi());
    doc.merge(semester_rollovers::SemesterRolloversApi::openapi());
    doc.merge(calendars::CalendarsApi::openapi());
    doc.merge(extracurriculars::ExtracurricularsApi::openapi());
    doc.merge(achievements::AchievementsApi::openapi());
}
