pub(crate) mod crud;
pub(crate) mod dto;
pub(crate) mod internal;
pub(crate) mod lifecycle;

use axum::Router;
use axum::routing::{get, patch, post};
use utoipa::OpenApi;

use crate::modules::academic_years::domain::{
    AcademicYearDto, AcademicYearSummaryDto, CreateAcademicYearInput, UpdateAcademicYearInput,
};
use crate::modules::academic_years::http::dto::{
    AcademicYearIdsRequest, ActivateAcademicYearRequest,
};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        crud::handle_list_academic_years,
        crud::handle_get_academic_year,
        crud::handle_create_academic_year,
        crud::handle_update_academic_year,
        crud::handle_delete_academic_year,
        lifecycle::handle_activate_academic_year,
        lifecycle::handle_deactivate_academic_year,
        internal::handle_get_active_academic_year,
        internal::handle_list_academic_years_internal,
        internal::handle_list_academic_years_by_ids,
        internal::handle_get_academic_year_summary,
    ),
    components(schemas(
        AcademicYearDto,
        AcademicYearSummaryDto,
        CreateAcademicYearInput,
        UpdateAcademicYearInput,
        AcademicYearIdsRequest,
        ActivateAcademicYearRequest,
    ))
)]
pub(crate) struct AcademicYearsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/academic-years",
            get(crud::handle_list_academic_years).post(crud::handle_create_academic_year),
        )
        .route(
            "/academic-years/active",
            get(internal::handle_get_active_academic_year),
        )
        .route(
            "/academic-years/list",
            get(internal::handle_list_academic_years_internal),
        )
        .route(
            "/academic-years/by-ids",
            post(internal::handle_list_academic_years_by_ids),
        )
        .route(
            "/academic-years/{id}",
            get(crud::handle_get_academic_year)
                .patch(crud::handle_update_academic_year)
                .delete(crud::handle_delete_academic_year),
        )
        .route(
            "/academic-years/{id}/activate",
            patch(lifecycle::handle_activate_academic_year),
        )
        .route(
            "/academic-years/{id}/deactivate",
            patch(lifecycle::handle_deactivate_academic_year),
        )
        .route(
            "/academic-years/{id}/summary",
            get(internal::handle_get_academic_year_summary),
        )
}
