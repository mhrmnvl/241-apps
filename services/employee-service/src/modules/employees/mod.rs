pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

pub(crate) use http::import_export::BulkImportEmployeesForm;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::state::EmployeeState;

pub(crate) fn router() -> Router<EmployeeState> {
    http::router()
}

pub(crate) fn import_export_router() -> Router<EmployeeState> {
    http::import_export_router()
}

pub(crate) fn bulk_router() -> Router<EmployeeState> {
    http::bulk_router()
}

pub(crate) async fn list_roster_user_ids(pool: &PgPool) -> Result<Vec<Uuid>, AppError> {
    repo::internal_queries::list_roster_user_ids(pool).await
}
