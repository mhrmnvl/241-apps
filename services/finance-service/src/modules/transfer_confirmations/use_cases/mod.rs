pub(in crate::modules::transfer_confirmations) mod approve;
pub(in crate::modules::transfer_confirmations) mod create_me;
pub(in crate::modules::transfer_confirmations) mod download_proof;
pub(in crate::modules::transfer_confirmations) mod list;
pub(in crate::modules::transfer_confirmations) mod list_bank_accounts;
pub(in crate::modules::transfer_confirmations) mod reject;

use platform_core::audit_log::audit;
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_confirmation_audit(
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
