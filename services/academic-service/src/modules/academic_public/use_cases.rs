use platform_core::error::AppError;
use sqlx::PgPool;

use super::domain::build_summary;
use super::dtos::AcademicPublicSummaryDto;
use super::repo;

pub(crate) async fn get_summary(pool: &PgPool) -> Result<AcademicPublicSummaryDto, AppError> {
    let raw = repo::load_raw_summary(pool).await?;
    Ok(build_summary(raw))
}
