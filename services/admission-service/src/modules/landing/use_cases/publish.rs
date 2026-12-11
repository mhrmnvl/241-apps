use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::gc;
use crate::modules::landing::domain::build_overview;
use crate::modules::landing::dto::LandingDraftOverviewDto;
use crate::modules::landing::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
) -> Result<LandingDraftOverviewDto, AppError> {
    let published_count = repo::sections::publish_all(&state.pool, actor_id).await?;
    if published_count == 0 {
        return Err(AppError::conflict(
            "NO_UNPUBLISHED_CHANGES",
            "Tidak ada perubahan untuk diterbitkan",
        ));
    }

    gc::run_unused_image_gc(state, Timestamp::now()).await;

    let actor_str = actor_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.landing.publish",
        "admission_landing_sections",
        None,
        Some(json!({ "publishedCount": published_count })),
    )
    .await;

    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::from(build_overview(&rows)))
}
