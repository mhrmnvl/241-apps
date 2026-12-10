use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::approvals::domain::ApprovalWorkflowDto;
use crate::modules::approvals::repo;

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
    id: Uuid,
) -> Result<ApprovalWorkflowDto, AppError> {
    let mut conn = pool.acquire().await?;
    repo::workflow_repo::get_workflow(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::not_found("Alur persetujuan tidak ditemukan"))
}
