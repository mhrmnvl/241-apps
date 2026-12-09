pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::enrollments::domain::{EnrollmentDto, ListEnrollmentsFilter};
use crate::state::StudentState;

pub use http::EnrollmentsApi;

pub fn router() -> Router<StudentState> {
    http::router()
}

pub fn bulk_router() -> Router<StudentState> {
    http::bulk_router()
}

pub async fn ensure_enrollment(
    state: &StudentState,
    student_id: Uuid,
    classroom_id: Uuid,
) -> Result<(), AppError> {
    use_cases::ensure::execute(state, student_id, classroom_id).await
}

pub async fn find_active_semester_for_student(
    pool: &PgPool,
    student_id: Uuid,
) -> Result<Option<(Uuid, Uuid)>, AppError> {
    repo::queries::find_active_semester_for_student(pool, student_id).await
}

pub async fn list_active_for_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, AppError> {
    repo::queries::list_active_for_semester(pool, semester_id).await
}

pub async fn list_classmates_for_classroom(
    state: &StudentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    limit: i64,
) -> Result<Vec<EnrollmentDto>, AppError> {
    let filter = ListEnrollmentsFilter {
        student_id: None,
        classroom_id: Some(classroom_id),
        semester_id: Some(semester_id),
        academic_year_id: None,
        status: None,
    };
    let page = PaginationParams {
        page: Some(1),
        limit: Some(limit),
    }
    .normalize();
    let result = use_cases::list::execute(state, &filter, page).await?;
    Ok(result.items)
}
