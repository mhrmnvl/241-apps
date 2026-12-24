use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams, SortOrder};
use uuid::Uuid;

use super::refs::{find_optional_student_fail_soft, find_optional_student_strict};
use crate::modules::savings::dto::{
    ListSavingsTransactionsQuery, StudentSavingsTransactionDto,
    StudentSavingsTransactionListResponse, StudentSavingsTransactionsMetaDto,
};
use crate::modules::savings::repo::{ListSavingsTransactionsFilter, reader, tx_reader};
use crate::platform::student_lookup::StudentLookupRef;
use crate::state::FinanceState;

#[derive(Debug, Clone)]
pub struct PayerSavingsPage {
    pub data: Vec<StudentSavingsTransactionDto>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub account_id: Option<Uuid>,
    pub user_id: Uuid,
    pub current_balance: i64,
    pub is_active: bool,
}

pub(in crate::modules::savings) async fn execute(
    state: &FinanceState,
    user_id: Uuid,
    query: ListSavingsTransactionsQuery,
) -> Result<StudentSavingsTransactionListResponse, AppError> {
    let pagination = normalize_pagination(&query)?;
    let account = reader::find_account_by_user_id(&state.pool, user_id).await?;
    let student = if account.is_some() {
        find_optional_student_fail_soft(state, user_id).await
    } else {
        find_optional_student_strict(state, user_id).await?
    };

    let Some(account) = account else {
        return build_empty_account_response(user_id, student, pagination);
    };

    let filter = build_tx_filter(account.id, &query, pagination);
    let (rows, total) = tx_reader::find_paginated_transactions(&state.pool, &filter).await?;
    let data = rows
        .into_iter()
        .map(StudentSavingsTransactionDto::from)
        .collect();
    Ok(StudentSavingsTransactionListResponse::ok(
        data,
        StudentSavingsTransactionsMetaDto {
            total,
            page: pagination.page,
            limit: pagination.limit,
            account_id: Some(account.id),
            user_id: account.user_id,
            student_id: student.as_ref().map(|s| s.id),
            student_nis: student.as_ref().map(|s| s.nis.clone()),
            student_name: student.and_then(|s| s.full_name),
            current_balance: account.current_balance,
            is_active: account.is_active,
        },
    ))
}

pub async fn get_savings_for_payer(
    state: &FinanceState,
    user_id: Uuid,
    query: ListSavingsTransactionsQuery,
) -> Result<PayerSavingsPage, AppError> {
    let pagination = normalize_pagination(&query)?;
    let Some(account) = reader::find_account_by_user_id(&state.pool, user_id).await? else {
        return Ok(PayerSavingsPage {
            data: Vec::new(),
            total: 0,
            page: pagination.page,
            limit: pagination.limit,
            account_id: None,
            user_id,
            current_balance: 0,
            is_active: true,
        });
    };
    let filter = build_tx_filter(account.id, &query, pagination);
    let (rows, total) = tx_reader::find_paginated_transactions(&state.pool, &filter).await?;
    Ok(PayerSavingsPage {
        data: rows
            .into_iter()
            .map(StudentSavingsTransactionDto::from)
            .collect(),
        total,
        page: pagination.page,
        limit: pagination.limit,
        account_id: Some(account.id),
        user_id: account.user_id,
        current_balance: account.current_balance,
        is_active: account.is_active,
    })
}

fn normalize_pagination(
    query: &ListSavingsTransactionsQuery,
) -> Result<NormalizedPagination, AppError> {
    PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()
}

fn build_tx_filter(
    savings_account_id: Uuid,
    query: &ListSavingsTransactionsQuery,
    pagination: NormalizedPagination,
) -> ListSavingsTransactionsFilter {
    ListSavingsTransactionsFilter {
        savings_account_id,
        limit: pagination.limit,
        offset: pagination.offset,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
        tx_type: query.tx_type,
        status: query.status,
        from_date: query.from_date,
        to_date: query.to_date,
    }
}

fn build_empty_account_response(
    user_id: Uuid,
    student: Option<StudentLookupRef>,
    pagination: NormalizedPagination,
) -> Result<StudentSavingsTransactionListResponse, AppError> {
    let Some(student) = student else {
        return Err(AppError::not_found("SAVINGS_ACCOUNT_NOT_FOUND"));
    };
    Ok(StudentSavingsTransactionListResponse::ok(
        Vec::new(),
        StudentSavingsTransactionsMetaDto {
            total: 0,
            page: pagination.page,
            limit: pagination.limit,
            account_id: None,
            user_id,
            student_id: Some(student.id),
            student_nis: Some(student.nis),
            student_name: student.full_name,
            current_balance: 0,
            is_active: true,
        },
    ))
}
