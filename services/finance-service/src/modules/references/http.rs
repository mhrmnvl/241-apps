use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};

use super::dto::{
    AcademicYearRefDto, AdmissionApplicationRef, ClassroomRef, GradeRef, ListClassroomsQuery,
    SearchApplicantsQuery, SearchStudentsQuery, SemesterRef, StudentLookupRef,
};
use crate::platform::academic_lookup::ClassroomListQuery;
use crate::platform::admission_lookup::AdmissionSearchQuery;
use crate::platform::student_lookup::StudentSearchQuery;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-references/academic-years",
            get(handle_list_academic_years),
        )
        .route("/finance-references/semesters", get(handle_list_semesters))
        .route("/finance-references/grades", get(handle_list_grades))
        .route(
            "/finance-references/classrooms",
            get(handle_list_classrooms),
        )
        .route("/finance-references/students", get(handle_list_students))
        .route(
            "/finance-references/applicants",
            get(handle_list_applicants),
        )
}

#[utoipa::path(
    get,
    path = "/finance-references/academic-years",
    tag = "Finance References",
    responses(
        (status = 200, body = ApiResponse<Vec<AcademicYearRefDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_academic_years(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
) -> Result<ApiResponse<Vec<AcademicYearRefDto>>, AppError> {
    assert_any_permission(&user, &["finance-reports.read", "finance-budgets.read"])?;
    let (years_res, active_res) = tokio::join!(
        state.academic_lookup.list_academic_years(),
        state.academic_lookup.active_academic_year(),
    );
    let years = years_res?;
    let active_id = active_res.ok().flatten().map(|item| item.id);
    let items = years
        .into_iter()
        .map(|year| {
            let is_active = active_id == Some(year.id);
            AcademicYearRefDto::from_ref(year, is_active)
        })
        .collect();
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/finance-references/semesters",
    tag = "Finance References",
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterRef>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
) -> Result<ApiResponse<Vec<SemesterRef>>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let items = state.academic_lookup.list_semesters().await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/finance-references/grades",
    tag = "Finance References",
    responses(
        (status = 200, body = ApiResponse<Vec<GradeRef>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_grades(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
) -> Result<ApiResponse<Vec<GradeRef>>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let items = state.academic_lookup.list_grades().await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/finance-references/classrooms",
    tag = "Finance References",
    params(ListClassroomsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomRef>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ListClassroomsQuery>,
) -> Result<ApiResponse<Vec<ClassroomRef>>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let items = state
        .academic_lookup
        .list_classrooms(&ClassroomListQuery {
            academic_year_id: query.academic_year_id,
            grade_id: query.grade_id,
        })
        .await?;
    Ok(ApiResponse::ok(items))
}

#[utoipa::path(
    get,
    path = "/finance-references/students",
    tag = "Finance References",
    params(SearchStudentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<StudentLookupRef>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_students(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<SearchStudentsQuery>,
) -> Result<PaginatedResponse<StudentLookupRef>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = StudentSearchQuery {
        search: query.search,
        status: query.status,
        grade_id: query.grade_id,
        classroom_id: query.classroom_id,
    };
    let found = state.student_lookup.list_students(&filter, page).await?;
    Ok(found.into())
}

#[utoipa::path(
    get,
    path = "/finance-references/applicants",
    tag = "Finance References",
    params(SearchApplicantsQuery),
    responses(
        (status = 200, body = PaginatedResponse<AdmissionApplicationRef>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_applicants(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<SearchApplicantsQuery>,
) -> Result<PaginatedResponse<AdmissionApplicationRef>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = AdmissionSearchQuery {
        search: query.search,
        status: query.status,
        wave_id: query.wave_id,
    };
    let found = state
        .admission_lookup
        .list_applications(&filter, page)
        .await?;
    Ok(found.into())
}
