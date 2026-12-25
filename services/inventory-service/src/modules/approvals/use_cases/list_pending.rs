use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use sqlx::PgPool;

use crate::modules::approvals::domain::{PendingApprovalDto, PendingApprovalsQuery};
use crate::modules::approvals::repo;
use crate::modules::reference_data::domain::InventoryStatusKey;

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
    query: PendingApprovalsQuery,
) -> Result<(Vec<PendingApprovalDto>, i64, i64, i64), AppError> {
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let role_code = query
        .role_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_uppercase);
    let mut conn = pool.acquire().await?;
    let loan_pending_id =
        repo::fetch_system_status_id(&mut conn, InventoryStatusKey::LoanPending).await?;
    let (items, total) = repo::approval_queries::list_pending_approvals(
        &mut conn,
        loan_pending_id,
        role_code.as_deref(),
        page,
    )
    .await?;
    Ok((items, total, page.page, page.limit))
}
