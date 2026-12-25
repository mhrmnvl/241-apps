pub(in crate::modules::savings) mod deposit;
pub(in crate::modules::savings) mod list_accounts;
pub(in crate::modules::savings) mod list_transactions;
pub(super) mod refs;
pub(in crate::modules::savings) mod void;
pub(in crate::modules::savings) mod withdraw;

use platform_core::audit_log::audit;
use serde_json::Value;
use uuid::Uuid;

use crate::state::FinanceState;

pub(super) async fn write_savings_audit(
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
