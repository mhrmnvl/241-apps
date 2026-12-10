use platform_core::error::AppError;

use crate::modules::fee_configs::domain::normalize_search_pattern;
use crate::modules::fee_configs::dto::{FeePackageDto, ListFeePackagesQuery};
use crate::modules::fee_configs::repo::package_repo::list_packages;
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    query: ListFeePackagesQuery,
) -> Result<Vec<FeePackageDto>, AppError> {
    let search_pattern = normalize_search_pattern(query.search.as_deref())?;
    let rows = list_packages(&state.pool, query.is_active, search_pattern.as_deref()).await?;
    Ok(rows.into_iter().map(FeePackageDto::from).collect())
}
