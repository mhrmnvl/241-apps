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

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::Value;
use uuid::Uuid;

use crate::state::CorrespondenceState;

const INCOMING_RESOURCE: &str = "incoming_letter";
const DISPOSITION_RESOURCE: &str = "letter_disposition";

pub(super) async fn write_incoming_audit(
    state: &CorrespondenceState,
    actor_user_id: &str,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: INCOMING_RESOURCE.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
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
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: DISPOSITION_RESOURCE.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
