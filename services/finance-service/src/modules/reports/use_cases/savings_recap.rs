use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_directory::resolve_students_by_user_ids;
use super::payer_single::search_students_by_query;
use crate::modules::reports::domain::{
    SavingsRecapReport, SavingsRecapTotals, build_savings_recap_report, resolve_as_of_date,
    validate_optional_search,
};
use crate::modules::reports::repo::stage2_savings_reader::read_savings_accounts_with_totals;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct GetSavingsRecapInput {
    pub as_of_date: Option<NaiveDate>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetSavingsRecapInput,
) -> Result<SavingsRecapReport, AppError> {
    let as_of_date = resolve_as_of_date(input.as_of_date, state.tz);
    let search = validate_optional_search(input.search.as_deref())?;

    let search_match = match search.as_deref() {
        Some(term) => {
            let (user_ids, by_user_id) = search_students_by_query(state, term).await?;
            if user_ids.is_empty() {
                return Ok(SavingsRecapReport {
                    as_of_date,
                    items: Vec::new(),
                    totals: SavingsRecapTotals {
                        account_count: 0,
                        total_deposits: 0,
                        total_withdrawals: 0,
                        total_savings_liability: 0,
                    },
                });
            }
            Some((user_ids, by_user_id))
        }
        None => None,
    };

    let user_id_filter = search_match.as_ref().map(|(ids, _)| ids.as_slice());
    let accounts = read_savings_accounts_with_totals(
        &state.pool,
        user_id_filter,
        input.is_active,
        Some(as_of_date),
    )
    .await?;

    let students_by_user_id = if let Some((_, by_user_id)) = search_match {
        by_user_id
    } else {
        let uids: Vec<Uuid> = accounts.iter().map(|a| a.user_id).collect();
        resolve_students_by_user_ids(state, &uids, &HashMap::new(), None).await
    };

    Ok(build_savings_recap_report(
        as_of_date,
        &accounts,
        &students_by_user_id,
    ))
}
