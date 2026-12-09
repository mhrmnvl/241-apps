pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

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
