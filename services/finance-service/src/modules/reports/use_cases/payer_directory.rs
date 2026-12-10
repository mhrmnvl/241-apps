use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::payer_mapper::{to_payer_directory_entry, to_student_lookup_ref};
use crate::modules::bills::BillRow;
use crate::modules::reports::domain::PayerDirectoryEntry;
use crate::platform::admission_lookup::AdmissionApplicationRef;
use crate::platform::student_lookup::{StudentLookupRef, StudentSearchQuery, StudentStatusFilter};
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

pub(super) const CATALOG_SEARCH_LIMIT: i64 = 1000;

pub(super) async fn resolve_students_by_user_ids(
    state: &FinanceState,
    user_ids: &[Uuid],
    known_student_ids: &HashMap<Uuid, Uuid>,
    status_hint: Option<StudentStatusFilter>,
) -> HashMap<Uuid, StudentLookupRef> {
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut by_user_id: HashMap<Uuid, StudentLookupRef> = HashMap::new();
    if unique.is_empty() {
        return by_user_id;
    }

    ingest_student_search(
        state,
        &StudentSearchQuery {
            limit: Some(CATALOG_SEARCH_LIMIT),
            ..StudentSearchQuery::default()
        },
        &mut by_user_id,
    )
    .await;

    if let Some(status) = status_hint
        && unique.iter().any(|uid| !by_user_id.contains_key(uid))
    {
        ingest_student_search(
            state,
            &StudentSearchQuery {
                status: Some(status),
                limit: Some(CATALOG_SEARCH_LIMIT),
                ..StudentSearchQuery::default()
            },
            &mut by_user_id,
        )
        .await;
    }

    let missing_known: Vec<Uuid> = unique
        .iter()
        .filter(|uid| !by_user_id.contains_key(uid))
        .filter_map(|uid| known_student_ids.get(uid).copied())
        .collect();
    ingest_students_by_ids(state, &missing_known, &mut by_user_id).await;

    let still_missing: Vec<Uuid> = unique
        .into_iter()
        .filter(|uid| !by_user_id.contains_key(uid))
        .collect();
    if !still_missing.is_empty() {
        lookup_missing_students_by_user_ids(state, &still_missing, &mut by_user_id).await;
    }
    by_user_id
}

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

async fn ingest_student_search(
    state: &FinanceState,
    query: &StudentSearchQuery,
    target: &mut HashMap<Uuid, StudentLookupRef>,
) {
    match state.student_lookup.search_students(query).await {
        Ok(rows) => {
            for row in rows {
                target.entry(row.user_id).or_insert(row);
            }
        }
        Err(err) => {
            tracing::warn!(error = %err, "student catalog lookup failed for report");
        }
    }
}

async fn ingest_students_by_ids(
    state: &FinanceState,
    student_ids: &[Uuid],
    target: &mut HashMap<Uuid, StudentLookupRef>,
) {
    if student_ids.is_empty() {
        return;
    }
    match state.student_lookup.list_by_ids(student_ids).await {
        Ok(refs) => {
            for r in refs {
                target
                    .entry(r.user_id)
                    .or_insert_with(|| to_student_lookup_ref(&r));
            }
        }
        Err(err) => {
            tracing::warn!(error = %err, "student list_by_ids failed for report");
        }
    }
}

async fn lookup_missing_students_by_user_ids(
    state: &FinanceState,
    user_ids: &[Uuid],
    target: &mut HashMap<Uuid, StudentLookupRef>,
) {
    let mut found_student_ids = Vec::new();
    for &uid in user_ids {
        if let Ok(Some(sid)) = state.student_lookup.find_student_id_by_user_id(uid).await {
            found_student_ids.push(sid);
        }
    }
    ingest_students_by_ids(state, &found_student_ids, target).await;
}
