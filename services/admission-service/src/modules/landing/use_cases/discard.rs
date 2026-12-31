use jiff::Timestamp;
use service_kit::error::AppError;
use uuid::Uuid;

use super::{gc, get_landing};
use crate::modules::landing::dto::LandingDraftOverviewDto;
use crate::modules::landing::repo;
use crate::state::AdmissionState;
use service_kit::audit_log::audit;

pub(in crate::modules::landing) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
) -> Result<LandingDraftOverviewDto, AppError> {
    repo::sections::discard_all(&state.pool).await?;
    gc::run_unused_image_gc(state, Timestamp::now()).await;

    let actor_str = actor_id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor_str),
        "admission-landing.discard",
        None,
        None,
    )
    .await;

    get_landing::draft(state).await
}
