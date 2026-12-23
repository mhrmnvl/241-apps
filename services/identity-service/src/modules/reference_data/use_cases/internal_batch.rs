use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, RegionNodeResponseDto, ReligionResponseDto, is_valid_region_code,
};
use crate::modules::reference_data::repo::{queries, regions_repo};

const MAX_ID_BATCH: usize = 200;
const MAX_REGION_CODES: usize = 50;

pub async fn active_religions(pool: &PgPool) -> Result<Vec<ReligionResponseDto>, AppError> {
    queries::list_active_religions(pool).await
}

pub async fn religions_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ReligionResponseDto>, AppError> {
    if ids.len() > MAX_ID_BATCH {
        return Err(AppError::bad_request(
            "Maksimal 200 ID dalam satu permintaan",
        ));
    }
    queries::find_religions_by_ids(pool, ids).await
}

pub async fn blood_types_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<BloodTypeResponseDto>, AppError> {
    if ids.len() > MAX_ID_BATCH {
        return Err(AppError::bad_request(
            "Maksimal 200 ID dalam satu permintaan",
        ));
    }
    queries::find_blood_types_by_ids(pool, ids).await
}

pub async fn regions_by_codes(
    pool: &PgPool,
    codes: &[String],
) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    if codes.len() > MAX_REGION_CODES {
        return Err(AppError::bad_request(
            "Maksimal 50 kode wilayah dalam satu permintaan",
        ));
    }
    let mut clean = Vec::with_capacity(codes.len());
    for raw in codes {
        let code = raw.trim();
        if !is_valid_region_code(code) {
            return Err(AppError::bad_request(format!(
                "Kode wilayah {code} tidak valid"
            )));
        }
        clean.push(code.to_owned());
    }
    regions_repo::find_regions_by_codes(pool, &clean).await
}
