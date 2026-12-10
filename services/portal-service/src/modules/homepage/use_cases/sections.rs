use platform_core::error::AppError;

use super::super::domain::{HomepageSectionSettingDto, UpdateHomepageSectionInput, to_setting_dto};
use super::super::repo;
use crate::state::PortalState;

pub(crate) async fn list_sections(
    state: &PortalState,
) -> Result<Vec<HomepageSectionSettingDto>, AppError> {
    let rows = repo::list_sections(&state.pool).await?;
    Ok(rows.into_iter().map(to_setting_dto).collect())
}

pub(crate) async fn update_section(
    state: &PortalState,
    key: &str,
    input: UpdateHomepageSectionInput,
) -> Result<HomepageSectionSettingDto, AppError> {
    input.validate()?;
    let trimmed_key = key.trim();
    if trimmed_key.is_empty() {
        return Err(AppError::not_found("Seksi beranda tidak ditemukan"));
    }
    let updated = repo::update_section(
        &state.pool,
        trimmed_key,
        input.item_count,
        input.is_enabled,
        input.display_order,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Seksi beranda tidak ditemukan"))?;
    state.public_cache.invalidate().await;
    Ok(to_setting_dto(updated))
}
