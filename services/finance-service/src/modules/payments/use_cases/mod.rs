pub(in crate::modules::payments) mod create;
pub(in crate::modules::payments) mod download_proof;
pub(in crate::modules::payments) mod get;
pub(in crate::modules::payments) mod list;
pub(in crate::modules::payments) mod receipt;
pub(in crate::modules::payments) mod upload_proof;
pub(in crate::modules::payments) mod void;

use platform_core::audit_log::audit;
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_payment_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    audit(
        state.audit_log.as_ref(),
        Some(actor_id.to_string()),
        action,
        Some(resource_id.to_string()),
        Some(metadata),
    )
    .await;
}
