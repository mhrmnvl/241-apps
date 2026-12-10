use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::payer_mapper::to_payer_directory_entry;
pub(super) use super::student_directory::{CATALOG_SEARCH_LIMIT, resolve_students_by_user_ids};
use crate::modules::bills::BillRow;
use crate::modules::reports::domain::PayerDirectoryEntry;
use crate::platform::admission_lookup::AdmissionApplicationRef;
use crate::platform::student_lookup::StudentStatusFilter;
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

pub(super) async fn resolve_for_bills(
    state: &FinanceState,
    bills: &[BillRow],
    status_hint: Option<StudentStatusFilter>,
) -> HashMap<Uuid, PayerDirectoryEntry> {
    let mut result = HashMap::new();
    if bills.is_empty() {
        return result;
    }
    let applicant_ids: Vec<Uuid> = bills
        .iter()
        .filter(|b| b.payer_kind == PayerKind::Applicant)
        .map(|b| b.payer_user_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let admissions = fetch_admissions_fail_soft(state, &applicant_ids).await;

    let mut known_student_ids = HashMap::new();
    for bill in bills {
        if bill.payer_kind == PayerKind::Student
            && let Some(sid) = bill.student_id
        {
            known_student_ids.entry(bill.payer_user_id).or_insert(sid);
        }
    }

    let student_uids: Vec<Uuid> = bills
        .iter()
        .map(|b| b.payer_user_id)
        .filter(|uid| !admissions.contains_key(uid))
        .collect();
    let students =
        resolve_students_by_user_ids(state, &student_uids, &known_student_ids, status_hint).await;

    for bill in bills {
        result.entry(bill.payer_user_id).or_insert_with(|| {
            to_payer_directory_entry(
                bill.payer_user_id,
                students.get(&bill.payer_user_id),
                admissions.get(&bill.payer_user_id),
                Some(bill),
            )
        });
    }
    result
}

pub(super) async fn fetch_admissions_fail_soft(
    state: &FinanceState,
    user_ids: &[Uuid],
) -> HashMap<Uuid, AdmissionApplicationRef> {
    if user_ids.is_empty() {
        return HashMap::new();
    }
    match state.admission_lookup.find_by_user_ids(user_ids).await {
        Ok(apps) => apps.into_iter().map(|a| (a.user_id, a)).collect(),
        Err(err) => {
            tracing::warn!(error = %err, "admission lookup failed for report enrichment");
            HashMap::new()
        }
    }
}
