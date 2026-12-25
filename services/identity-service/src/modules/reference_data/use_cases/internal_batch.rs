use platform_core::error::AppError;
use platform_core::ids::check_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, RegionNodeResponseDto, ReligionResponseDto, is_valid_region_code,
};
use crate::modules::reference_data::repo::{queries, regions_repo};

pub async fn active_religions(pool: &PgPool) -> Result<Vec<ReligionResponseDto>, AppError> {
    queries::list_active_religions(pool).await
}

pub async fn religions_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ReligionResponseDto>, AppError> {
    check_batch(ids.len())?;
    queries::find_religions_by_ids(pool, ids).await
}

pub async fn blood_types_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<BloodTypeResponseDto>, AppError> {
    check_batch(ids.len())?;
    queries::find_blood_types_by_ids(pool, ids).await
}

pub async fn regions_by_codes(
    pool: &PgPool,
    codes: &[String],
) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    check_batch(codes.len())?;
    let mut clean = Vec::with_capacity(codes.len());
    for raw in codes {
        let code = raw.trim();
        if !is_valid_region_code(code) {
            return Err(AppError::bad_request("INVALID_REGION_CODE").with("code", code));
        }
        clean.push(code.to_owned());
    }
    regions_repo::find_regions_by_codes(pool, &clean).await
}
