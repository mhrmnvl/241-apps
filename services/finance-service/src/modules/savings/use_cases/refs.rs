use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::accounts::{AccountRow, find_account_by_code_tx};
use crate::modules::cash_accounts::{CashAccountRow, find_cash_account_by_id_tx};
use crate::modules::funds::{FundRow, find_fund_by_code_tx};
use crate::platform::student_lookup::{StudentRef, StudentSearchQuery};
use crate::state::FinanceState;

const SAVINGS_FUND_CODE: &str = "TABUNGAN";
const SAVINGS_LIABILITY_COA_CODE: &str = "2101";
const STUDENT_SEARCH_LIMIT: i64 = 1000;

pub(super) struct SavingsSystemRefs {
    pub cash_account: Option<CashAccountRow>,
    pub savings_fund: Option<FundRow>,
    pub savings_liability_account: Option<AccountRow>,
}

pub(super) async fn resolve_student_strict(
    state: &FinanceState,
    user_id: Uuid,
) -> Result<StudentRef, AppError> {
    find_optional_student_strict(state, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Santri tidak ditemukan untuk userId tersebut"))
}

pub(super) async fn find_optional_student_strict(
    state: &FinanceState,
    user_id: Uuid,
) -> Result<Option<StudentRef>, AppError> {
    let Some(student_id) = state
        .student_lookup
        .find_student_id_by_user_id(user_id)
        .await?
    else {
        return Ok(None);
    };
    let mut rows = state.student_lookup.list_by_ids(&[student_id]).await?;
    Ok(rows.pop())
}

pub(super) async fn find_optional_student_fail_soft(
    state: &FinanceState,
    user_id: Uuid,
) -> Option<StudentRef> {
    match find_optional_student_strict(state, user_id).await {
        Ok(student) => student,
        Err(err) => {
            tracing::warn!(user_id = %user_id, error = %err, "student lookup failed for savings read");
            None
        }
    }
}

pub(super) async fn search_students_by_query(
    state: &FinanceState,
    search: &str,
) -> Result<(Vec<Uuid>, HashMap<Uuid, StudentRef>), AppError> {
    let rows = state
        .student_lookup
        .search_students(&StudentSearchQuery {
            search: Some(search.to_owned()),
            limit: Some(STUDENT_SEARCH_LIMIT),
            ..StudentSearchQuery::default()
        })
        .await?;
    let mut by_user_id = HashMap::with_capacity(rows.len());
    for row in rows {
        by_user_id.insert(
            row.user_id,
            StudentRef {
                id: row.id,
                user_id: row.user_id,
                nis: row.nis,
                full_name: row.full_name,
            },
        );
    }
    let user_ids = by_user_id.keys().copied().collect();
    Ok((user_ids, by_user_id))
}

pub(super) async fn resolve_students_fail_soft(
    state: &FinanceState,
    user_ids: &[Uuid],
) -> HashMap<Uuid, StudentRef> {
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return HashMap::new();
    }
    let mut by_user_id = HashMap::new();
    let catalog = match state
        .student_lookup
        .search_students(&StudentSearchQuery {
            limit: Some(STUDENT_SEARCH_LIMIT),
            ..StudentSearchQuery::default()
        })
        .await
    {
        Ok(rows) => rows,
        Err(err) => {
            tracing::warn!(error = %err, "student catalog lookup failed for savings accounts");
            return by_user_id;
        }
    };
    for row in catalog {
        by_user_id.insert(
            row.user_id,
            StudentRef {
                id: row.id,
                user_id: row.user_id,
                nis: row.nis,
                full_name: row.full_name,
            },
        );
    }
    resolve_missing_students_fail_soft(state, &unique, &mut by_user_id).await;
    by_user_id
}

async fn resolve_missing_students_fail_soft(
    state: &FinanceState,
    unique: &[Uuid],
    by_user_id: &mut HashMap<Uuid, StudentRef>,
) {
    let mut missing_student_ids = Vec::new();
    for &uid in unique {
        if by_user_id.contains_key(&uid) {
            continue;
        }
        if let Ok(Some(sid)) = state.student_lookup.find_student_id_by_user_id(uid).await {
            missing_student_ids.push(sid);
        }
    }
    if missing_student_ids.is_empty() {
        return;
    }
    if let Ok(refs) = state.student_lookup.list_by_ids(&missing_student_ids).await {
        for r in refs {
            by_user_id.insert(r.user_id, r);
        }
    }
}

pub(super) async fn load_savings_system_refs_tx(
    tx: &mut Transaction<'_, Postgres>,
    cash_account_id: Uuid,
) -> Result<SavingsSystemRefs, AppError> {
    let cash_account = find_cash_account_by_id_tx(&mut **tx, cash_account_id).await?;
    let savings_fund = find_fund_by_code_tx(&mut **tx, SAVINGS_FUND_CODE).await?;
    let savings_liability_account =
        find_account_by_code_tx(&mut **tx, SAVINGS_LIABILITY_COA_CODE).await?;
    Ok(SavingsSystemRefs {
        cash_account,
        savings_fund,
        savings_liability_account,
    })
}
