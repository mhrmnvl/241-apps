use jiff::Timestamp;
use platform_core::error::AppError;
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
    repo::sections::discard_all(&state.pool).await?;
    gc::run_unused_image_gc(state, Timestamp::now()).await;

    let actor_str = actor_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.landing.discard",
        "admission_landing_sections",
        None,
        None,
    )
    .await;

    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::from(build_overview(&rows)))
}
