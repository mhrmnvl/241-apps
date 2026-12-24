pub(crate) mod create_disposition;
pub(crate) mod create_incoming;
pub(crate) mod delete_disposition;
pub(crate) mod delete_incoming;
pub(crate) mod download_file;
pub(crate) mod get_incoming;
pub(crate) mod list_incoming;
pub(crate) mod update_disposition;
pub(crate) mod update_incoming;
pub(crate) mod upload_file;

use platform_core::audit_log::audit;
use serde_json::Value;
use uuid::Uuid;

use crate::state::CorrespondenceState;

pub(super) async fn write_incoming_audit(
    state: &CorrespondenceState,
    actor_user_id: &str,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        action,
        Some(resource_id.to_string()),
        Some(metadata),
    )
    .await;
}

pub(super) async fn write_disposition_audit(
    state: &CorrespondenceState,
    actor_user_id: &str,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        action,
        Some(resource_id.to_string()),
        Some(metadata),
    )
    .await;
}
