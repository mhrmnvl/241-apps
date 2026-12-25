use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::dto::{ListCategoriesQuery, TransactionCategoryDto};
use crate::modules::funds::repo::{category_repo, fund_repo};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    fund_id: Option<Uuid>,
    query: ListCategoriesQuery,
) -> Result<Vec<TransactionCategoryDto>, AppError> {
    if let Some(id) = fund_id
        && fund_repo::find_fund_by_id_tx(&state.pool, id)
            .await?
            .is_none()
    {
        return Err(AppError::not_found("FUND_NOT_FOUND"));
    }
    let rows = category_repo::list_categories(
        &state.pool,
        fund_id,
        query.direction,
        query.scope,
        query.is_active,
    )
    .await?;
    Ok(rows.into_iter().map(TransactionCategoryDto::from).collect())
}
