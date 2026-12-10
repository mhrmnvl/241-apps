use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use crate::modules::graduations::domain::{ListGraduationsFilter, StudentGraduationDto};
use crate::modules::graduations::repo::{GraduationRow, queries};
use crate::modules::graduations::use_cases::{decorate_rows, decorate_with_profiles, unique_ids};
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::StudentState;

pub(crate) struct ListGraduationsResult {
    pub items: Vec<StudentGraduationDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &StudentState,
    filter: &ListGraduationsFilter,
    page: NormalizedPagination,
) -> Result<ListGraduationsResult, AppError> {
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if let Some(raw_needle) = search {
        return list_with_search(state, filter.academic_year_id, page, raw_needle).await;
    }

    let (rows, total) = queries::list_paginated(&state.pool, filter.academic_year_id, page).await?;
    let items = decorate_rows(state, rows).await?;
    Ok(ListGraduationsResult { items, total })
}

async fn list_with_search(
    state: &StudentState,
    academic_year_id: Option<Uuid>,
    page: NormalizedPagination,
    raw_needle: &str,
) -> Result<ListGraduationsResult, AppError> {
    let rows = queries::list_all_matching(&state.pool, academic_year_id).await?;
    if rows.is_empty() {
        return Ok(ListGraduationsResult {
            items: Vec::new(),
            total: 0,
        });
    }

    let user_ids = unique_ids(rows.iter().map(|row| row.student_user_id));
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    let needle = raw_needle.to_lowercase();

    let filtered: Vec<GraduationRow> = rows
        .into_iter()
        .filter(|row| matches_search(row, &profiles, &needle))
        .collect();
    let total = i64::try_from(filtered.len()).unwrap_or(i64::MAX);

    let start = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(page.limit).unwrap_or(0);
    let page_rows: Vec<GraduationRow> = filtered.into_iter().skip(start).take(limit).collect();

    let items = decorate_with_profiles(state, page_rows, &profiles).await?;
    Ok(ListGraduationsResult { items, total })
}

fn matches_search(
    row: &GraduationRow,
    profiles: &HashMap<Uuid, ProfileSummary>,
    needle: &str,
) -> bool {
    let name_matches = profiles
        .get(&row.student_user_id)
        .is_some_and(|profile| profile.name.to_lowercase().contains(needle));

    name_matches
        || row.student_nis.to_lowercase().contains(needle)
        || row.student_nisn.to_lowercase().contains(needle)
}
