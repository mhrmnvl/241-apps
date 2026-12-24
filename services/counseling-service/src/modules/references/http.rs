use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use crate::modules::references::dto::{
    EmployeeReferenceDto, SearchStudentsQuery, StudentContextDto, StudentReferenceDto,
};
use crate::modules::references::use_cases;
use crate::platform::academic_lookup::{ClassroomRef, SemesterRef};
use crate::platform::profile_lookup::SchoolProfileRef;
use crate::state::CounselingState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_search_students,
        handle_get_student_context,
        handle_list_semesters,
        handle_list_classrooms,
        handle_list_employees,
        handle_get_school_profile,
    ),
    components(schemas(StudentReferenceDto, StudentContextDto, EmployeeReferenceDto,))
)]
pub(crate) struct ReferencesApi;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-references/students",
            get(handle_search_students),
        )
        .route(
            "/counseling-references/students/{studentId}/context",
            get(handle_get_student_context),
        )
        .route(
            "/counseling-references/semesters",
            get(handle_list_semesters),
        )
        .route(
            "/counseling-references/classrooms",
            get(handle_list_classrooms),
        )
        .route(
            "/counseling-references/employees",
            get(handle_list_employees),
        )
        .route(
            "/counseling-references/school-profile",
            get(handle_get_school_profile),
        )
}

const REFERENCES_READ_PERMISSIONS: &[&str] = &[
    "counseling-dashboard.read",
    "counseling-incidents.read",
    "counseling-incidents.create",
    "counseling-incidents.update",
    "counseling-cases.read",
    "counseling-cases.create",
    "counseling-cases.update",
    "counseling-letters.read",
    "counseling-letters.create",
    "counseling-letters.update",
    "counseling-letters.settings",
    "counseling-gate-passes.read",
    "counseling-gate-passes.manage",
    "counseling-activities.read",
    "counseling-activities.manage",
];

fn assert_references_read(user: &AuthenticatedUser) -> Result<(), AppError> {
    assert_any_permission(user, REFERENCES_READ_PERMISSIONS)
}

#[utoipa::path(
    get,
    path = "/counseling-references/students",
    tag = "Counseling References",
    params(SearchStudentsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<StudentReferenceDto>>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_search_students(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<SearchStudentsQuery>,
) -> Result<ApiResponse<Vec<StudentReferenceDto>>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(
        use_cases::search_students(&state, query).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-references/students/{studentId}/context",
    tag = "Counseling References",
    params(("studentId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<StudentContextDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_student_context(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(student_id): Path<Uuid>,
) -> Result<ApiResponse<StudentContextDto>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(
        use_cases::get_student_context(&state, student_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-references/semesters",
    tag = "Counseling References",
    responses(
        (status = 200, body = ApiResponse<Vec<SemesterRef>>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_semesters(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
) -> Result<ApiResponse<Vec<SemesterRef>>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(
        state.academic_lookup.list_semesters().await?,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-references/classrooms",
    tag = "Counseling References",
    responses(
        (status = 200, body = ApiResponse<Vec<ClassroomRef>>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_classrooms(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
) -> Result<ApiResponse<Vec<ClassroomRef>>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(
        state.academic_lookup.list_classrooms().await?,
    ))
}

#[utoipa::path(
    get,
    path = "/counseling-references/employees",
    tag = "Counseling References",
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeReferenceDto>>),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_employees(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
) -> Result<ApiResponse<Vec<EmployeeReferenceDto>>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(use_cases::list_employees(&state).await?))
}

#[utoipa::path(
    get,
    path = "/counseling-references/school-profile",
    tag = "Counseling References",
    responses(
        (status = 200, body = ApiResponse<SchoolProfileRef>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_school_profile(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
) -> Result<ApiResponse<SchoolProfileRef>, AppError> {
    assert_references_read(&user)?;
    Ok(ApiResponse::ok(
        state.profile_lookup.get_school_profile().await?,
    ))
}
