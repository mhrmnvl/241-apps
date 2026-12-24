use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::gc;
use crate::modules::landing::domain::build_overview;
use crate::modules::landing::dto::LandingDraftOverviewDto;
use crate::modules::landing::repo;
use crate::state::AdmissionState;
use platform_core::audit_log::audit;

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
) -> Result<LandingDraftOverviewDto, AppError> {
    let published_count = repo::sections::publish_all(&state.pool, actor_id).await?;
    if published_count == 0 {
        return Err(AppError::conflict("NO_UNPUBLISHED_CHANGES"));
    }

    gc::run_unused_image_gc(state, Timestamp::now()).await;

    let actor_str = actor_id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-landing.publish",
        None,
        Some(json!({ "publishedCount": published_count })),
    )
    .await;

    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::from(build_overview(&rows)))
}
