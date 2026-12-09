use platform_core::error::AppError;
use sqlx::PgPool;

use super::domain::{AcademicSettingDto, AcademicSettingSummaryDto, UpdateAcademicSettingInput};
use super::repo;

pub(super) async fn get_settings(pool: &PgPool) -> Result<AcademicSettingDto, AppError> {
    repo::find_singleton(pool)
        .await?
        .ok_or_else(|| AppError::not_found("Pengaturan akademik tidak ditemukan"))
}

pub(super) async fn update_settings(
    pool: &PgPool,
    input: UpdateAcademicSettingInput,
) -> Result<AcademicSettingDto, AppError> {
    let validated = input.validate()?;
    repo::update_singleton(pool, &validated).await
}

pub(super) async fn get_summary(
    pool: &PgPool,
) -> Result<Option<AcademicSettingSummaryDto>, AppError> {
    repo::find_summary(pool).await
}
