mod crud;
mod dto;
mod internal;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::semesters::domain::{
    CreateSemesterInput, SemesterAcademicYearRefDto, SemesterContextDto, SemesterCountDto,
    SemesterDto, SemesterSummaryDto, SemesterTypeRefDto, UpdateSemesterInput,
};
use crate::modules::semesters::http::dto::SemesterIdsRequest;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud::handle_list_semesters,
        crud::handle_get_semester,
        crud::handle_create_semester,
        crud::handle_update_semester,
        crud::handle_activate_semester,
        crud::handle_deactivate_semester,
        crud::handle_delete_semester,
        internal::handle_get_active_semester,
        internal::handle_list_semesters_internal,
        internal::handle_list_semesters_by_ids,
        internal::handle_list_semesters_by_academic_year,
        internal::handle_get_semester_context,
        internal::handle_get_semester_summary,
    ),
    components(schemas(
        SemesterDto,
        SemesterAcademicYearRefDto,
        SemesterTypeRefDto,
        SemesterCountDto,
        SemesterContextDto,
        SemesterSummaryDto,
        CreateSemesterInput,
        UpdateSemesterInput,
        SemesterIdsRequest,
    ))
)]
pub(crate) struct SemestersApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/semesters",
            get(crud::handle_list_semesters).post(crud::handle_create_semester),
        )
        .route(
            "/semesters/active",
            get(internal::handle_get_active_semester),
        )
        .route(
            "/semesters/list",
            get(internal::handle_list_semesters_internal),
        )
        .route(
            "/semesters/by-ids",
            post(internal::handle_list_semesters_by_ids),
        )
        .route(
            "/semesters/by-academic-year/{academicYearId}",
            get(internal::handle_list_semesters_by_academic_year),
        )
        .route(
            "/semesters/{id}",
            get(crud::handle_get_semester)
                .patch(crud::handle_update_semester)
                .delete(crud::handle_delete_semester),
        )
        .route(
            "/semesters/{id}/activate",
            patch(crud::handle_activate_semester),
        )
        .route(
            "/semesters/{id}/deactivate",
            patch(crud::handle_deactivate_semester),
        )
        .route(
            "/semesters/{id}/context",
            get(internal::handle_get_semester_context),
        )
        .route(
            "/semesters/{id}/summary",
            get(internal::handle_get_semester_summary),
        )
}
