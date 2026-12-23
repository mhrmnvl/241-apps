use platform_core::error::AppError;

use crate::modules::settings::domain::{BootstrapSettingValues, CorrespondenceSetting};
use crate::modules::settings::repo;
use crate::state::CorrespondenceState;

pub async fn execute(state: &CorrespondenceState) -> Result<CorrespondenceSetting, AppError> {
    if let Some(existing) = repo::find_default(&state.pool).await? {
        return Ok(existing);
    }
    let outcome = state.identity_lookup.get_school_profile().await;
    let bootstrap = BootstrapSettingValues::from_school_profile(outcome.data.as_ref());
    repo::insert_default_if_missing(&state.pool, &bootstrap).await?;
    repo::find_default(&state.pool)
        .await?
        .ok_or_else(|| AppError::internal("default correspondence settings missing after insert"))
}
