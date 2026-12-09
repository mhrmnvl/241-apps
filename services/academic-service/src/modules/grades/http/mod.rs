mod academic_years;
mod dto;
mod grades;
mod internal;

use axum::Router;
use axum::routing::{delete, get, post};
use utoipa::OpenApi;

use crate::modules::grades::domain::{
    AssignCurriculumInput, CreateGradeInput, GradeAcademicYearCurriculumRefDto,
    GradeAcademicYearDto, GradeAcademicYearGradeRefDto, GradeAcademicYearYearRefDto, GradeDto,
    GradeSummaryDto, UpdateGradeInput,
};
use crate::modules::grades::http::dto::GradeIdsRequest;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        grades::handle_list_grades,
        grades::handle_get_grade,
        grades::handle_create_grade,
        grades::handle_update_grade,
        grades::handle_delete_grade,
        internal::handle_list_active_grades,
        internal::handle_list_grade_levels,
        internal::handle_list_grades_by_ids,
        internal::handle_get_grade_by_level,
        academic_years::handle_list_grade_academic_years,
        academic_years::handle_assign_curriculum,
        academic_years::handle_delete_grade_academic_year,
    ),
    components(schemas(
        GradeDto,
        GradeSummaryDto,
        CreateGradeInput,
        UpdateGradeInput,
        GradeIdsRequest,
        GradeAcademicYearDto,
        GradeAcademicYearGradeRefDto,
        GradeAcademicYearYearRefDto,
        GradeAcademicYearCurriculumRefDto,
        AssignCurriculumInput,
    ))
)]
pub(crate) struct GradesApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/grades",
            get(grades::handle_list_grades).post(grades::handle_create_grade),
        )
        .route("/grades/active", get(internal::handle_list_active_grades))
        .route("/grades/levels", get(internal::handle_list_grade_levels))
        .route("/grades/by-ids", post(internal::handle_list_grades_by_ids))
        .route(
            "/grades/by-level/{level}",
            get(internal::handle_get_grade_by_level),
        )
        .route(
            "/grades/{id}",
            get(grades::handle_get_grade)
                .patch(grades::handle_update_grade)
                .delete(grades::handle_delete_grade),
        )
        .route(
            "/grade-academic-years",
            get(academic_years::handle_list_grade_academic_years)
                .post(academic_years::handle_assign_curriculum),
        )
        .route(
            "/grade-academic-years/{id}",
            delete(academic_years::handle_delete_grade_academic_year),
        )
}
