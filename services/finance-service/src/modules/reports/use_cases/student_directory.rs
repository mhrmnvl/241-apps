use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use platform_core::error::AppError;
use tokio::task::JoinSet;
use uuid::Uuid;

use super::payer_mapper::{from_lookup_ref, from_student_ref};
use crate::modules::reports::domain::ResolvedStudent;
use crate::platform::student_lookup::{StudentLookupPort, StudentSearchQuery, StudentStatusFilter};
use crate::state::FinanceState;

pub(super) const CATALOG_SEARCH_LIMIT: i64 = 1000;
const STUDENT_LOOKUP_CONCURRENCY: usize = 20;

fn catalog_query(status: Option<StudentStatusFilter>) -> StudentSearchQuery {
    StudentSearchQuery {
        status,
        limit: Some(CATALOG_SEARCH_LIMIT),
        ..StudentSearchQuery::default()
    }
}

pub(super) async fn resolve_students_by_user_ids(
    state: &FinanceState,
    user_ids: &[Uuid],
    known_student_ids: &HashMap<Uuid, Uuid>,
    status_hint: Option<StudentStatusFilter>,
) -> HashMap<Uuid, ResolvedStudent> {
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut by_user_id: HashMap<Uuid, ResolvedStudent> = HashMap::new();
    if unique.is_empty()
        || !ingest_student_search(state, &catalog_query(None), &mut by_user_id).await
    {
        return by_user_id;
    }

    if let Some(status) = status_hint
        && unique.iter().any(|uid| !by_user_id.contains_key(uid))
        && !ingest_student_search(state, &catalog_query(Some(status)), &mut by_user_id).await
    {
        return by_user_id;
    }

    let missing_known: Vec<Uuid> = unique
        .iter()
        .filter(|uid| !by_user_id.contains_key(uid))
        .filter_map(|uid| known_student_ids.get(uid).copied())
        .collect();
    if !ingest_students_by_ids(state, &missing_known, &mut by_user_id).await {
        return by_user_id;
    }

    let still_missing: Vec<Uuid> = unique
        .into_iter()
        .filter(|uid| !by_user_id.contains_key(uid))
        .collect();
    if !still_missing.is_empty() {
        lookup_missing_students_by_user_ids(state, &still_missing, &mut by_user_id).await;
    }
    by_user_id
}

async fn ingest_student_search(
    state: &FinanceState,
    query: &StudentSearchQuery,
    target: &mut HashMap<Uuid, ResolvedStudent>,
) -> bool {
    match state.student_lookup.search_students(query).await {
        Ok(rows) => {
            for row in rows {
                target
                    .entry(row.user_id)
                    .or_insert_with(|| from_lookup_ref(row));
            }
            true
        }
        Err(err) => {
            tracing::warn!(error = %err, "student catalog lookup failed for report");
            false
        }
    }
}

async fn ingest_students_by_ids(
    state: &FinanceState,
    student_ids: &[Uuid],
    target: &mut HashMap<Uuid, ResolvedStudent>,
) -> bool {
    if student_ids.is_empty() {
        return true;
    }
    match state.student_lookup.list_by_ids(student_ids).await {
        Ok(refs) => {
            for r in refs {
                target
                    .entry(r.user_id)
                    .or_insert_with(|| from_student_ref(&r));
            }
            true
        }
        Err(err) => {
            tracing::warn!(error = %err, "student list_by_ids failed for report");
            false
        }
    }
}

fn is_upstream_unavailable(err: &AppError) -> bool {
    matches!(
        err,
        AppError::ServiceUnavailable { .. }
            | AppError::Internal { .. }
            | AppError::Unauthorized { .. }
    )
}

fn warn_lookup_err(err: &dyn std::fmt::Display) {
    tracing::warn!(error = %err, "student by-user lookup failed for report");
}

fn handle_chunk_join_result(
    joined: Result<Result<Option<Uuid>, AppError>, tokio::task::JoinError>,
    found_student_ids: &mut Vec<Uuid>,
) -> bool {
    match joined {
        Ok(Ok(Some(sid))) => {
            found_student_ids.push(sid);
            true
        }
        Ok(Ok(None)) => true,
        Ok(Err(err)) => {
            warn_lookup_err(&err);
            !is_upstream_unavailable(&err)
        }
        Err(err) => {
            warn_lookup_err(&err);
            false
        }
    }
}

async fn resolve_user_id_chunk(
    student_lookup: &Arc<dyn StudentLookupPort>,
    chunk: &[Uuid],
    found_student_ids: &mut Vec<Uuid>,
) -> bool {
    let mut set = JoinSet::new();
    for &uid in chunk {
        let lookup = Arc::clone(student_lookup);
        set.spawn(async move { lookup.find_student_id_by_user_id(uid).await });
    }
    while let Some(joined) = set.join_next().await {
        if !handle_chunk_join_result(joined, found_student_ids) {
            set.abort_all();
            return false;
        }
    }
    true
}

async fn lookup_missing_students_by_user_ids(
    state: &FinanceState,
    user_ids: &[Uuid],
    target: &mut HashMap<Uuid, ResolvedStudent>,
) {
    let mut found_student_ids = Vec::new();
    for chunk in user_ids.chunks(STUDENT_LOOKUP_CONCURRENCY) {
        if !resolve_user_id_chunk(&state.student_lookup, chunk, &mut found_student_ids).await {
            return;
        }
    }
    let _ = ingest_students_by_ids(state, &found_student_ids, target).await;
}
