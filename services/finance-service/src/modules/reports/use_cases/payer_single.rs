use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_directory::{CATALOG_SEARCH_LIMIT, fetch_admissions_fail_soft};
use super::payer_mapper::{from_lookup_ref, from_student_ref, to_payer_directory_entry};
use crate::modules::bills::BillRow;
use crate::modules::reports::domain::{PayerDirectoryEntry, ResolvedStudent};
use crate::platform::student_lookup::{StudentRef, StudentSearchQuery};
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

const TARGETED_SEARCH_LIMIT: i64 = 10;

pub(super) async fn find_optional_student_by_user_id(
    state: &FinanceState,
    user_id: Uuid,
) -> Option<ResolvedStudent> {
    let student_id = lookup_student_id_fail_soft(state, user_id).await?;
    let student_ref = fetch_single_student_fail_soft(state, student_id).await?;
    Some(enrich_student_ref(state, &student_ref).await)
}

async fn lookup_student_id_fail_soft(state: &FinanceState, user_id: Uuid) -> Option<Uuid> {
    match state
        .student_lookup
        .find_student_id_by_user_id(user_id)
        .await
    {
        Ok(id) => id,
        Err(err) => {
            tracing::warn!(user_id = %user_id, error = %err, "student lookup failed for report");
            None
        }
    }
}

async fn fetch_single_student_fail_soft(
    state: &FinanceState,
    student_id: Uuid,
) -> Option<StudentRef> {
    match state.student_lookup.list_by_ids(&[student_id]).await {
        Ok(mut rows) => rows.pop(),
        Err(err) => {
            tracing::warn!(student_id = %student_id, error = %err, "student batch lookup failed");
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
    let mut student_service_ok = true;
    match find_from_known_student_bill(state, user_id, fallback_bills).await {
        KnownBillStudentLookup::Found(entry) => return Some(entry),
        KnownBillStudentLookup::UpstreamFailed => student_service_ok = false,
        KnownBillStudentLookup::Missing => {}
    }

    let mut admission_checked = false;
    if first_bill.is_some_and(|b| b.payer_kind == PayerKind::Applicant) {
        admission_checked = true;
        if let Some(entry) = find_from_admission(state, user_id, first_bill).await {
            return Some(entry);
        }
    }

    if student_service_ok
        && let Some(student) = find_optional_student_by_user_id(state, user_id).await
    {
        return Some(to_payer_directory_entry(
            user_id,
            Some(&student),
            None,
            first_bill,
        ));
    }

    if !admission_checked && let Some(entry) = find_from_admission(state, user_id, first_bill).await
    {
        return Some(entry);
    }

    first_bill.map(|bill| to_payer_directory_entry(user_id, None, None, Some(bill)))
}

enum KnownBillStudentLookup {
    Found(PayerDirectoryEntry),
    Missing,
    UpstreamFailed,
}

async fn find_from_known_student_bill(
    state: &FinanceState,
    user_id: Uuid,
    fallback_bills: &[BillRow],
) -> KnownBillStudentLookup {
    let Some(known_sid) = fallback_bills.iter().find_map(|b| {
        (b.payer_kind == PayerKind::Student)
            .then_some(b.student_id)
            .flatten()
    }) else {
        return KnownBillStudentLookup::Missing;
    };
    let refs = match state.student_lookup.list_by_ids(&[known_sid]).await {
        Ok(rows) => rows,
        Err(err) => {
            tracing::warn!(student_id = %known_sid, error = %err, "student batch lookup failed");
            return KnownBillStudentLookup::UpstreamFailed;
        }
    };
    let Some(stu) = refs.first() else {
        return KnownBillStudentLookup::Missing;
    };
    let enriched = enrich_student_ref(state, stu).await;
    KnownBillStudentLookup::Found(to_payer_directory_entry(
        user_id,
        Some(&enriched),
        None,
        fallback_bills.first(),
    ))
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
            limit: Some(CATALOG_SEARCH_LIMIT),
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

async fn enrich_student_ref(state: &FinanceState, ref_item: &StudentRef) -> ResolvedStudent {
    if !ref_item.nis.is_empty()
        && let Ok(matches) = state
            .student_lookup
            .search_students(&StudentSearchQuery {
                search: Some(ref_item.nis.clone()),
                limit: Some(TARGETED_SEARCH_LIMIT),
                ..StudentSearchQuery::default()
            })
            .await
        && let Some(exact) = matches
            .into_iter()
            .find(|m| m.id == ref_item.id || m.user_id == ref_item.user_id)
    {
        return from_lookup_ref(exact);
    }
    from_student_ref(ref_item)
}
