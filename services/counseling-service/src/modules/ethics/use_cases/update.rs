use platform_core::audit_log::AuditLogClient;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::ethics::domain::{EthicsRule, UpdateEthicsRuleInput};
use crate::modules::ethics::repo;
use crate::modules::ethics::use_cases::write_ethics_audit;

pub(crate) async fn execute(
    pool: &PgPool,
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    id: Uuid,
    input: UpdateEthicsRuleInput,
) -> Result<EthicsRule, AppError> {
    let validated = input.validate()?;
    let updated = repo::update(pool, id, &validated).await?;
    write_ethics_audit(
        audit_log,
        actor_user_id,
        "counseling.ethics.updated",
        updated.id,
        serde_json::to_value(&updated).ok(),
    )
    .await;
    Ok(updated)
}
