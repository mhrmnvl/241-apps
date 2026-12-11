use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use super::gc;
use crate::modules::landing::domain::{LandingSectionKey, build_overview};
use crate::modules::landing::dto::{LandingDraftOverviewDto, SaveLandingSectionRequest};
use crate::modules::landing::repo;
use crate::modules::landing::schemas::{collect_image_ids, parse_landing_section};
use crate::state::AdmissionState;

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    raw_key: &str,
    req: SaveLandingSectionRequest,
) -> Result<LandingDraftOverviewDto, AppError> {
    let key = LandingSectionKey::parse(raw_key)?;
    let document = parse_landing_section(key, req.content)?;
    let image_ids = collect_image_ids(&document);
    if !image_ids.is_empty() {
        let found = repo::images::find_images_by_ids(&state.pool, &image_ids).await?;
        if found.len() != image_ids.len() {
            return Err(AppError::bad_request("Gambar tidak ditemukan"));
        }
    }
    repo::sections::save_draft(&state.pool, key, &document, actor_id).await?;
    gc::run_unused_image_gc(state, Timestamp::now()).await;
    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::from(build_overview(&rows)))
}
