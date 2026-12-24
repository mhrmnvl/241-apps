pub mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::settings::domain::SettingAssetSlot;
use crate::state::CorrespondenceState;

pub use http::UploadSettingAssetForm;
pub use use_cases::get_setting::execute as get_or_bootstrap_setting;

pub(crate) async fn find_asset_key(
    pool: &PgPool,
    slot: SettingAssetSlot,
) -> Result<Option<String>, AppError> {
    let setting = repo::find_default(pool).await?;
    Ok(setting.and_then(|row| row.storage_key(slot).map(str::to_owned)))
}

pub fn router() -> Router<CorrespondenceState> {
    http::router()
}

pub fn upload_router() -> Router<CorrespondenceState> {
    http::upload_router()
}
