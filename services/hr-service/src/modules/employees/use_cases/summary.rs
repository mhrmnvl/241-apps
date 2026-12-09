use platform_core::error::AppError;
use sqlx::PgPool;

use super::super::domain::EmployeeSummaryDto;
use super::super::repo;

pub(crate) async fn execute(pool: &PgPool) -> Result<EmployeeSummaryDto, AppError> {
    repo::queries::load_summary(pool).await
}
