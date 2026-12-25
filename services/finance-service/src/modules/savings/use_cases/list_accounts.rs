use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::{PaginationParams, SortOrder};
use uuid::Uuid;

use super::refs::search_students_by_query;
use crate::clients::student_lookup::{StudentLookupRef, find_students_fail_soft};
use crate::modules::savings::domain::SavingsAccountRow;
use crate::modules::savings::dto::{
    ListSavingsAccountsQuery, StudentSavingsAccountDto, StudentSavingsAccountListMetaDto,
    StudentSavingsAccountListResponse,
};
use crate::modules::savings::repo::{ListSavingsAccountsFilter, reader};
use crate::shared::search::search_term;
use crate::state::FinanceState;

pub(in crate::modules::savings) async fn execute(
    state: &FinanceState,
    query: ListSavingsAccountsQuery,
) -> Result<StudentSavingsAccountListResponse, AppError> {
    let search = search_term(query.search.as_deref())?;
    let pagination = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;

    let Some((user_ids_filter, search_map)) =
        resolve_search_filter(state, search.as_deref()).await?
    else {
        let total_savings_liability = reader::sum_total_liability(&state.pool).await?;
        return Ok(StudentSavingsAccountListResponse::ok(
            Vec::new(),
            StudentSavingsAccountListMetaDto {
                total: 0,
                page: pagination.page,
                limit: pagination.limit,
                total_savings_liability,
            },
        ));
    };

    let filter = ListSavingsAccountsFilter {
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        user_ids: user_ids_filter,
        is_active: query.is_active,
    };
    let (rows, total, total_savings_liability) =
        reader::find_paginated_accounts(&state.pool, &filter).await?;
    let by_user_id = if let Some(map) = search_map {
        map
    } else {
        let uids: Vec<Uuid> = rows.iter().map(|a| a.user_id).collect();
        find_students_fail_soft(&*state.student_lookup, &uids).await
    };
    let data = enrich_accounts(rows, &by_user_id);

    Ok(StudentSavingsAccountListResponse::ok(
        data,
        StudentSavingsAccountListMetaDto {
            total,
            page: pagination.page,
            limit: pagination.limit,
            total_savings_liability,
        },
    ))
}

type SearchFilterResult = Option<(Option<Vec<Uuid>>, Option<HashMap<Uuid, StudentLookupRef>>)>;

async fn resolve_search_filter(
    state: &FinanceState,
    search: Option<&str>,
) -> Result<SearchFilterResult, AppError> {
    let Some(term) = search else {
        return Ok(Some((None, None)));
    };
    let (matched_ids, matched_map) = search_students_by_query(state, term).await?;
    if matched_ids.is_empty() {
        return Ok(None);
    }
    Ok(Some((Some(matched_ids), Some(matched_map))))
}

fn enrich_accounts(
    rows: Vec<SavingsAccountRow>,
    by_user_id: &HashMap<Uuid, StudentLookupRef>,
) -> Vec<StudentSavingsAccountDto> {
    rows.into_iter()
        .map(|acc| {
            let student = by_user_id.get(&acc.user_id);
            StudentSavingsAccountDto {
                id: acc.id,
                user_id: acc.user_id,
                student_id: student.map(|s| s.id),
                student_nis: student.map(|s| s.nis.clone()),
                student_name: student.and_then(|s| s.full_name.clone()),
                current_balance: acc.current_balance,
                is_active: acc.is_active,
                created_at: acc.created_at,
                updated_at: acc.updated_at,
            }
        })
        .collect()
}
