use platform_core::audit_log::AuditLogClient;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::ethics::repo;
use crate::modules::ethics::use_cases::write_ethics_audit;

pub(crate) async fn execute(
    pool: &PgPool,
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    id: Uuid,
) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await?;
    write_ethics_audit(
        audit_log,
        actor_user_id,
        "counseling.ethics.deleted",
        id,
        None,
    )
    .await;
    Ok(())
}
