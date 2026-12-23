use platform_core::error::AppError;

use crate::modules::graduations::domain::{BulkGraduateInput, BulkGraduationResultDto};
use crate::modules::graduations::repo::commands;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: BulkGraduateInput,
) -> Result<BulkGraduationResultDto, AppError> {
    let validated = input.validate()?;
    let active_year = state
        .academic_lookup
        .find_active_academic_year()
        .await?
        .ok_or_else(|| {
            AppError::bad_request("Belum ada tahun ajaran aktif. Aktifkan tahun ajaran dahulu.")
        })?;
    let result = commands::bulk_graduate(&state.pool, active_year.id, &validated).await?;
    tracing::info!(
        graduated = result.graduated,
        skipped = result.skipped,
        held = result.held,
        "bulk graduation completed"
    );
    Ok(result)
}
