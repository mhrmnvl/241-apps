use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_directory::fetch_admissions_fail_soft;
use super::payer_mapper::{from_lookup_ref, to_payer_directory_entry};
use crate::modules::bills::BillRow;
use crate::modules::reports::domain::{PayerDirectoryEntry, ResolvedStudent};
use crate::platform::student_lookup::StudentSearchQuery;
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

pub(super) async fn find_student_by_user_id(
    state: &FinanceState,
    user_id: Uuid,
) -> Result<Option<ResolvedStudent>, AppError> {
    let student = state.student_lookup.find_by_user_id(user_id).await?;
    Ok(student.map(from_lookup_ref))
}

pub(super) async fn find_optional_student_by_user_id(
    state: &FinanceState,
    user_id: Uuid,
) -> Option<ResolvedStudent> {
    match find_student_by_user_id(state, user_id).await {
        Ok(student) => student,
        Err(err) => {
            tracing::warn!(user_id = %user_id, error = %err, "student lookup failed for report");
            None
        }
    }
}

pub(super) async fn find_optional_payer_by_user_id(
    state: &FinanceState,
    user_id: Uuid,
    fallback_bills: &[BillRow],
) -> Option<PayerDirectoryEntry> {
    let first_bill = fallback_bills.first();
    let has_student_bill = fallback_bills
        .iter()
        .any(|bill| bill.payer_kind == PayerKind::Student && bill.student_id.is_some());
    let ask_admission_first =
        !has_student_bill && first_bill.is_some_and(|b| b.payer_kind == PayerKind::Applicant);

    if ask_admission_first
        && let Some(entry) = find_from_admission(state, user_id, first_bill).await
    {
        return Some(entry);
    }
    if let Some(student) = find_optional_student_by_user_id(state, user_id).await {
        return Some(to_payer_directory_entry(
            user_id,
            Some(&student),
            None,
            first_bill,
        ));
    }
    if !ask_admission_first
        && let Some(entry) = find_from_admission(state, user_id, first_bill).await
    {
        return Some(entry);
    }
    first_bill.map(|bill| to_payer_directory_entry(user_id, None, None, Some(bill)))
}

async fn find_from_admission(
    state: &FinanceState,
    user_id: Uuid,
    first_bill: Option<&BillRow>,
) -> Option<PayerDirectoryEntry> {
    let apps = fetch_admissions_fail_soft(state, &[user_id]).await;
    apps.get(&user_id)
        .map(|app| to_payer_directory_entry(user_id, None, Some(app), first_bill))
}

pub(super) async fn search_students_by_query(
    state: &FinanceState,
    search: &str,
) -> Result<(Vec<Uuid>, HashMap<Uuid, ResolvedStudent>), AppError> {
    let rows = state
        .student_lookup
        .search_students(&StudentSearchQuery {
            search: Some(search.to_owned()),
            ..StudentSearchQuery::default()
        })
        .await?;
    let mut by_user_id = HashMap::with_capacity(rows.len());
    for row in rows {
        by_user_id.insert(row.user_id, from_lookup_ref(row));
    }
    let user_ids = by_user_id.keys().copied().collect();
    Ok((user_ids, by_user_id))
}
