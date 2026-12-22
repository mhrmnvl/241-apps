use platform_core::error::AppError;
use platform_core::sql::contains_pattern;

use crate::modules::accounts::domain::validate_search;
use crate::modules::accounts::dto::{AccountDto, ListAccountsQuery};
use crate::modules::accounts::repo::{self, ListAccountsFilter};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    query: ListAccountsQuery,
) -> Result<Vec<AccountDto>, AppError> {
    let search = validate_search(query.search.as_deref())?;
    let filter = ListAccountsFilter {
        account_type: query.account_type,
        is_posting: query.is_posting,
        is_active: query.is_active,
        search_pattern: contains_pattern(search.as_deref()),
    };
    let rows = repo::find_all(&state.pool, &filter).await?;
    Ok(rows.into_iter().map(AccountDto::from).collect())
}
