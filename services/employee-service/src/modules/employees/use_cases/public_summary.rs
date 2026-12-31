use service_kit::error::AppError;
use sqlx::PgPool;

use super::super::domain::{EmployeePublicSummaryDto, build_public_summary};
use super::super::repo;

pub(crate) async fn execute(pool: &PgPool) -> Result<EmployeePublicSummaryDto, AppError> {
    let total_employees = repo::internal_queries::count_employees(pool).await?;
    let positions = repo::internal_queries::list_active_positions(pool).await?;
    Ok(build_public_summary(total_employees, positions))
}
