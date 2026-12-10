use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::fiscal_periods::domain::{validate_period, validate_reopen_reason};
use crate::modules::fiscal_periods::dto::FiscalPeriodDto;
use crate::modules::fiscal_periods::repo;
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    year: i32,
    month: i32,
    raw_reason: &str,
    actor_id: Uuid,
) -> Result<FiscalPeriodDto, AppError> {
    validate_period(year, month)?;
    let reopen_reason = validate_reopen_reason(raw_reason)?;
    let reopened = repo::reopen(&state.pool, year, month, &reopen_reason, actor_id).await?;

    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "finance-periods.reopen".to_owned(),
            resource: "finance-periods".to_owned(),
            resource_id: Some(reopened.id.to_string()),
            metadata: Some(json!({
                "year": reopened.year,
                "month": reopened.month,
                "reopenReason": reopen_reason,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;

    Ok(FiscalPeriodDto::from(reopened))
}
