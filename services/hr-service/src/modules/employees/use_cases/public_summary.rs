use platform_core::error::AppError;
use sqlx::PgPool;

use super::super::domain::{EmployeePublicSummaryDto, build_public_summary};
use super::super::repo;

pub(crate) async fn execute(pool: &PgPool) -> Result<EmployeePublicSummaryDto, AppError> {
    let (total_employees, rows) = repo::internal_queries::fetch_public_summary_source(pool).await?;
    Ok(build_public_summary(total_employees, rows))
}
