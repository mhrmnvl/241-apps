use serde_json::json;
use service_kit::audit_log::audit;
use service_kit::error::AppError;
use uuid::Uuid;

use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    let (name, category_id) = repo::soft_delete(&state.pool, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-templates.delete",
        Some(id.to_string()),
        Some(json!({
            "name": name,
            "categoryId": category_id,
        })),
    )
    .await;
    Ok(())
}
