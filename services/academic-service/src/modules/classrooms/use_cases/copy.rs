use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::classrooms::domain::{CopyClassroomsInput, CopyClassroomsResultDto};
use crate::modules::classrooms::repo::{commands, queries};

pub(crate) async fn copy_to_academic_year(
    pool: &PgPool,
    input: CopyClassroomsInput,
) -> Result<CopyClassroomsResultDto, AppError> {
    if input.source_academic_year_id == input.target_academic_year_id {
        return Err(AppError::bad_request(
            "Tahun ajaran sumber dan tujuan harus berbeda",
        ));
    }
    let (source_exists, target_exists) = tokio::try_join!(
        queries::academic_year_exists(pool, input.source_academic_year_id),
        queries::academic_year_exists(pool, input.target_academic_year_id),
    )?;
    if !source_exists {
        return Err(AppError::bad_request("Tahun ajaran sumber tidak ditemukan"));
    }
    if !target_exists {
        return Err(AppError::bad_request("Tahun ajaran tujuan tidak ditemukan"));
    }
    let result = commands::copy_to_academic_year_tx(
        pool,
        input.source_academic_year_id,
        input.target_academic_year_id,
    )
    .await?;
    if result.created == 0 && result.skipped == 0 {
        return Err(AppError::bad_request(
            "Tahun ajaran sumber belum memiliki kelas untuk disalin",
        ));
    }
    Ok(result)
}
