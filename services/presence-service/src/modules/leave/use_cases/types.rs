use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    validate_leave_type_code, validate_leave_type_name, validate_quota_config,
};
use super::super::http::dto::{CreateLeaveTypeInput, LeaveTypeDto, UpdateLeaveTypeInput};
use super::super::repo::types::{
    InsertLeaveTypeParams, UpdateLeaveTypeParams, apply_leave_type_update_in_tx,
    find_leave_type_for_update_in_tx, insert_leave_type, list_leave_types, soft_delete_leave_type,
};
use crate::shared::error::PresenceHttpError;

pub(crate) async fn list(
    pool: &PgPool,
    include_inactive: bool,
) -> Result<Vec<LeaveTypeDto>, AppError> {
    let rows = list_leave_types(pool, include_inactive).await?;
    Ok(rows.into_iter().map(LeaveTypeDto::from).collect())
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateLeaveTypeInput,
) -> Result<LeaveTypeDto, PresenceHttpError> {
    let code = validate_leave_type_code(&input.code)?;
    let name = validate_leave_type_name(&input.name)?;
    validate_quota_config(input.consumes_quota, input.annual_quota)?;
    let row = insert_leave_type(
        pool,
        InsertLeaveTypeParams {
            code,
            name,
            treatment: input.treatment,
            consumes_quota: input.consumes_quota,
            annual_quota: input.annual_quota,
            requires_document: input.requires_document,
            applies_to: input.applies_to,
        },
    )
    .await?;
    Ok(LeaveTypeDto::from(row))
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateLeaveTypeInput,
) -> Result<LeaveTypeDto, PresenceHttpError> {
    let mut tx = pool.begin().await?;
    let existing = find_leave_type_for_update_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis cuti/izin tidak ditemukan"))?;
    let name = match input.name {
        Some(raw) => validate_leave_type_name(&raw)?,
        None => existing.name,
    };
    let consumes_quota = input.consumes_quota.unwrap_or(existing.consumes_quota);
    let annual_quota = match input.annual_quota {
        PatchField::Unchanged => existing.annual_quota,
        PatchField::Clear => None,
        PatchField::Set(val) => Some(val),
    };
    validate_quota_config(consumes_quota, annual_quota)?;
    let updated = apply_leave_type_update_in_tx(
        &mut tx,
        id,
        UpdateLeaveTypeParams {
            name,
            treatment: input.treatment.unwrap_or(existing.treatment),
            consumes_quota,
            annual_quota,
            requires_document: input
                .requires_document
                .unwrap_or(existing.requires_document),
            applies_to: input.applies_to.unwrap_or(existing.applies_to),
            is_active: input.is_active.unwrap_or(existing.is_active),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(LeaveTypeDto::from(updated))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<LeaveTypeDto, AppError> {
    let deleted = soft_delete_leave_type(pool, id).await?;
    Ok(LeaveTypeDto::from(deleted))
}
