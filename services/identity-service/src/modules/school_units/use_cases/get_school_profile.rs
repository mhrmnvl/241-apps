use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::school_units::domain::SchoolUnitProfileResponseDto;
use crate::modules::school_units::repo;

pub async fn execute(pool: &PgPool) -> Result<Option<SchoolUnitProfileResponseDto>, AppError> {
    repo::fetch_first_school_profile(pool).await
}
