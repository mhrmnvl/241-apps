use platform_core::error::AppError;

use crate::modules::fee_configs::dto::{FeeTypeDto, ListFeeTypesQuery};
use crate::modules::fee_configs::repo::fee_type_repo::{ListFeeTypesFilter, list_fee_types};
use crate::shared::search::search_pattern;
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    query: ListFeeTypesQuery,
) -> Result<Vec<FeeTypeDto>, AppError> {
    let filter = ListFeeTypesFilter {
        is_active: query.is_active,
        fund_id: query.fund_id,
        billing_cycle: query.billing_cycle,
        search_pattern: search_pattern(query.search.as_deref())?,
    };
    let rows = list_fee_types(&state.pool, &filter).await?;
    Ok(rows.into_iter().map(FeeTypeDto::from).collect())
}
