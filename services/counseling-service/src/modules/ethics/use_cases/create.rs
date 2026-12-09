use platform_core::audit_log::AuditLogClient;
use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::ethics::domain::{CreateEthicsRuleInput, EthicsRule};
use crate::modules::ethics::repo;
use crate::modules::ethics::use_cases::write_ethics_audit;

pub(crate) async fn execute(
    pool: &PgPool,
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    input: CreateEthicsRuleInput,
) -> Result<EthicsRule, AppError> {
    let validated = input.validate()?;
    let created = repo::insert(pool, &validated).await?;
    write_ethics_audit(
        audit_log,
        actor_user_id,
        "counseling.ethics.created",
        created.id,
        serde_json::to_value(&created).ok(),
    )
    .await;
    Ok(created)
}
