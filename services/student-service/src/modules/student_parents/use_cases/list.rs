use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use crate::modules::student_parents::domain::{ListStudentParentsFilter, StudentParentDto};
use crate::modules::student_parents::repo::{self, StudentParentRow};
use crate::modules::student_parents::use_cases::{
    decorate_rows, decorate_with_profiles, unique_ids,
};
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::StudentState;

pub(crate) struct ListStudentParentsResult {
    pub items: Vec<StudentParentDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ListStudentParentsFilter,
    page: NormalizedPagination,
) -> Result<ListStudentParentsResult, AppError> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if let Some(raw_needle) = search {
        return list_with_search(state, filter, page, raw_needle).await;
    }

    let (rows, total) = repo::list_paginated(&state.pool, filter, page).await?;
    let items = decorate_rows(state, rows).await?;
    Ok(ListStudentParentsResult { items, total })
}

async fn list_with_search(
    state: &StudentState,
    filter: &ListStudentParentsFilter,
    page: NormalizedPagination,
    raw_needle: &str,
) -> Result<ListStudentParentsResult, AppError> {
    let rows = repo::list_all_matching(&state.pool, filter).await?;
    if rows.is_empty() {
        return Ok(ListStudentParentsResult {
            items: Vec::new(),
            total: 0,
        });
    }

    let user_ids = unique_ids(rows.iter().map(|row| row.student_user_id));
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    let needle = raw_needle.to_lowercase();

    let filtered: Vec<StudentParentRow> = rows
        .into_iter()
        .filter(|row| matches_search(row, &profiles, &needle, filter.search_personal))
        .collect();
    let total = i64::try_from(filtered.len()).unwrap_or(i64::MAX);

    let start = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(page.limit).unwrap_or(0);
    let page_rows: Vec<StudentParentRow> = filtered.into_iter().skip(start).take(limit).collect();

    let items = decorate_with_profiles(state, page_rows, &profiles).await?;
    Ok(ListStudentParentsResult { items, total })
}

fn matches_search(
    row: &StudentParentRow,
    profiles: &HashMap<Uuid, ProfileSummary>,
    needle: &str,
    search_personal: bool,
) -> bool {
    let student_name_matches = profiles
        .get(&row.student_user_id)
        .is_some_and(|profile| profile.name.to_lowercase().contains(needle));

    student_name_matches
        || row.student_nis.to_lowercase().contains(needle)
        || row.student_nisn.to_lowercase().contains(needle)
        || row.parent_name.to_lowercase().contains(needle)
        || (search_personal && row.parent_nik.to_lowercase().contains(needle))
}
