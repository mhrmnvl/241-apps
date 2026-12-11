use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::domain::{
    BankAccountRow, validate_account_holder, validate_account_number, validate_bank_name,
    validate_sort_order,
};
use super::dto::{BankAccountDto, CreateBankAccountRequest, UpdateBankAccountRequest};
use super::repo;
use crate::shared::audit::record_audit;
use crate::state::AdmissionState;

async fn emit_audit(state: &AdmissionState, actor_id: Uuid, action: &str, row: &BankAccountRow) {
    let actor_str = actor_id.to_string();
    let res_id = row.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        action,
        "admission_bank_accounts",
        Some(&res_id),
        Some(json!({ "bankName": row.bank_name, "accountNumber": row.account_number })),
    )
    .await;
}

pub(super) async fn list(state: &AdmissionState) -> Result<Vec<BankAccountDto>, AppError> {
    let rows = repo::list_all(&state.pool).await?;
    Ok(rows.into_iter().map(BankAccountDto::from).collect())
}

pub(super) async fn create(
    state: &AdmissionState,
    actor_id: Uuid,
    req: CreateBankAccountRequest,
) -> Result<BankAccountDto, AppError> {
    let bank_name = validate_bank_name(&req.bank_name)?;
    let account_number = validate_account_number(&req.account_number)?;
    let account_holder = validate_account_holder(&req.account_holder)?;
    let sort_order = validate_sort_order(req.sort_order.unwrap_or(0))?;
    let is_active = req.is_active.unwrap_or(true);

    let created = repo::create(
        &state.pool,
        &bank_name,
        &account_number,
        &account_holder,
        sort_order,
        is_active,
    )
    .await?;
    emit_audit(state, actor_id, "admission.bank_account.create", &created).await;
    Ok(BankAccountDto::from(created))
}

pub(super) async fn update(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
    req: UpdateBankAccountRequest,
) -> Result<BankAccountDto, AppError> {
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Rekening tidak ditemukan"))?;
    let bank_name = match req.bank_name {
        Some(raw) => validate_bank_name(&raw)?,
        None => existing.bank_name,
    };
    let account_number = match req.account_number {
        Some(raw) => validate_account_number(&raw)?,
        None => existing.account_number,
    };
    let account_holder = match req.account_holder {
        Some(raw) => validate_account_holder(&raw)?,
        None => existing.account_holder,
    };
    let sort_order = validate_sort_order(req.sort_order.unwrap_or(existing.sort_order))?;
    let is_active = req.is_active.unwrap_or(existing.is_active);

    let updated = repo::update(
        &state.pool,
        id,
        &bank_name,
        &account_number,
        &account_holder,
        sort_order,
        is_active,
    )
    .await?;
    emit_audit(state, actor_id, "admission.bank_account.update", &updated).await;
    Ok(BankAccountDto::from(updated))
}

pub(super) async fn delete(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Rekening tidak ditemukan"))?;
    repo::soft_delete(&state.pool, id).await?;
    emit_audit(state, actor_id, "admission.bank_account.delete", &existing).await;
    Ok(())
}
