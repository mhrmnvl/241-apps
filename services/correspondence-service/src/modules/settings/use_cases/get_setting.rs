use platform_core::error::AppError;

use crate::modules::settings::domain::{BootstrapSettingValues, CorrespondenceSetting};
use crate::modules::settings::repo;
use crate::state::CorrespondenceState;

pub async fn execute(state: &CorrespondenceState) -> Result<CorrespondenceSetting, AppError> {
    let school = state.identity_lookup.required_school_profile().await?;
    if let Some(existing) = repo::find_default(&state.pool).await? {
        return Ok(existing.with_school(school));
    }
    let bootstrap = BootstrapSettingValues::from_school_profile(&school);
    repo::insert_default_if_missing(&state.pool, &bootstrap).await?;
    repo::find_default(&state.pool)
        .await?
        .map(|row| row.with_school(school))
        .ok_or_else(|| AppError::internal("default correspondence settings missing after insert"))
}
