use platform_core::error::AppError;

use crate::modules::downloads::dto::{ActiveDownloadDto, DownloadAdminDto};
use crate::modules::downloads::repo;
use crate::state::AdmissionState;

pub(in crate::modules::downloads) async fn all(
    state: &AdmissionState,
) -> Result<Vec<DownloadAdminDto>, AppError> {
    let rows = repo::reader::find_all(&state.pool).await?;
    Ok(rows.into_iter().map(DownloadAdminDto::from).collect())
}

pub(in crate::modules::downloads) async fn active(
    state: &AdmissionState,
) -> Result<Vec<ActiveDownloadDto>, AppError> {
    let rows = repo::reader::find_active(&state.pool).await?;
    Ok(rows.into_iter().map(ActiveDownloadDto::from).collect())
}
