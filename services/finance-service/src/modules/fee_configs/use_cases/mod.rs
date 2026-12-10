pub(in crate::modules::fee_configs) mod create_concession;
pub(in crate::modules::fee_configs) mod create_package;
pub(in crate::modules::fee_configs) mod create_type;
pub(in crate::modules::fee_configs) mod list_concessions;
pub(in crate::modules::fee_configs) mod list_packages;
pub(in crate::modules::fee_configs) mod list_types;
pub(in crate::modules::fee_configs) mod update_concession;
pub(in crate::modules::fee_configs) mod update_package;
pub(in crate::modules::fee_configs) mod update_type;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use serde_json::json;
use uuid::Uuid;

use crate::modules::fee_configs::domain::ConcessionRow;
use crate::state::FinanceState;

pub(super) async fn write_concession_audit(
    state: &FinanceState,
    actor_id: Uuid,
    action: &str,
    row: &ConcessionRow,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "finance-fee-configs".to_owned(),
            resource_id: Some(row.id.to_string()),
            metadata: Some(json!({
                "studentUserId": row.user_id,
                "feeTypeId": row.fee_type_id,
                "discountType": row.discount_type.as_str(),
                "discountValue": row.discount_value,
                "effectiveFrom": row.effective_from.to_string(),
                "effectiveTo": row.effective_to.map(|d| d.to_string()),
                "isActive": row.is_active,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
