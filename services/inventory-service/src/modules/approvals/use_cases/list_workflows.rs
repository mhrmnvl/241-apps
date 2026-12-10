use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::approvals::domain::ApprovalWorkflowDto;
use crate::modules::approvals::repo;

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
) -> Result<Vec<ApprovalWorkflowDto>, AppError> {
    let mut conn = pool.acquire().await?;
    repo::workflow_repo::list_workflows(&mut conn).await
}
