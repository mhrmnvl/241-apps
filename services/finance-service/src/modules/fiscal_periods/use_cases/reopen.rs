use platform_core::audit_log::audit;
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

    audit(
        state.audit_log.as_ref(),
        Some(actor_id.to_string()),
        "finance-periods.reopen",
        Some(reopened.id.to_string()),
        Some(json!({
            "year": reopened.year,
            "month": reopened.month,
            "reopenReason": reopen_reason,
        })),
    )
    .await;

    Ok(FiscalPeriodDto::from(reopened))
}
