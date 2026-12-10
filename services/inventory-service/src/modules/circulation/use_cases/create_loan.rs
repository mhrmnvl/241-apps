use std::collections::HashSet;

use chrono::NaiveDate;
use chrono_tz::Tz;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::circulation::domain::{InventoryLoanDto, validate_unique_unit_ids};
use crate::modules::circulation::repo;
use crate::modules::circulation::repo::history_queries::HistoryInsert;
use crate::modules::circulation::repo::loan_commands::{InsertLoanParams, LockedUnit};
use crate::modules::reference_data::domain::InventoryStatusKey;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateLoanInput {
    pub expected_return_date: NaiveDate,
    pub purpose: String,
    pub unit_ids: Vec<Uuid>,
}

struct LoanDraft<'a> {
    loan_number: &'a str,
    requester_id: Uuid,
    expected_return_date: NaiveDate,
    purpose: &'a str,
    unit_ids: &'a [Uuid],
}

async fn lock_and_validate_units(
    tx: &mut PgConnection,
    unit_ids: &[Uuid],
) -> Result<Vec<LockedUnit>, AppError> {
    let locked = repo::loan_commands::lock_active_units(tx, unit_ids).await?;
    if locked.len() != unit_ids.len() {
        return Err(AppError::bad_request_code(
            "UNIT_NOT_FOUND",
            "Satu atau lebih unit aset tidak ditemukan",
        ));
    }
    let asset_ids: Vec<Uuid> = locked
        .iter()
        .map(|u| u.asset_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if !repo::loan_commands::all_assets_active(tx, &asset_ids).await? {
        return Err(AppError::bad_request_code(
            "UNIT_NOT_FOUND",
            "Satu atau lebih aset induk telah dihapus",
        ));
    }
    let status_ids: Vec<Uuid> = locked
        .iter()
        .map(|u| u.status_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if !repo::loan_commands::all_statuses_lendable(tx, &status_ids).await? {
        return Err(AppError::bad_request_code(
            "UNIT_NOT_LENDABLE",
            "Satu atau lebih unit tidak tersedia untuk dipinjam",
        ));
    }
    Ok(locked)
}

async fn create_pending_loan(
    tx: &mut PgConnection,
    workflow_id: Uuid,
    loan_pending_id: Uuid,
    draft: &LoanDraft<'_>,
) -> Result<Uuid, AppError> {
    let params = InsertLoanParams {
        loan_number: draft.loan_number,
        requester_id: draft.requester_id,
        expected_return_date: draft.expected_return_date,
        purpose: draft.purpose,
        status_id: loan_pending_id,
        unit_ids: draft.unit_ids,
    };
    let loan_id = repo::loan_commands::insert_loan_with_items(tx, &params).await?;
    repo::loan_commands::update_units_status(tx, draft.unit_ids, loan_pending_id).await?;
    repo::loan_commands::create_approval_instance_and_link(
        tx,
        workflow_id,
        loan_id,
        loan_pending_id,
    )
    .await?;
    Ok(loan_id)
}

async fn create_auto_approved_loan(
    tx: &mut PgConnection,
    draft: &LoanDraft<'_>,
    locked: &[LockedUnit],
) -> Result<Uuid, AppError> {
    let loan_approved_id =
        repo::loan_commands::fetch_system_status_id(tx, InventoryStatusKey::LoanApproved).await?;
    let loaned_id =
        repo::loan_commands::fetch_system_status_id(tx, InventoryStatusKey::Loaned).await?;
    let tx_loan_out_id = repo::loan_commands::fetch_transaction_type_id(tx, "TX-LOAN-OUT").await?;

    let params = InsertLoanParams {
        loan_number: draft.loan_number,
        requester_id: draft.requester_id,
        expected_return_date: draft.expected_return_date,
        purpose: draft.purpose,
        status_id: loan_approved_id,
        unit_ids: draft.unit_ids,
    };
    let loan_id = repo::loan_commands::insert_loan_with_items(tx, &params).await?;
    repo::loan_commands::update_units_status(tx, draft.unit_ids, loaned_id).await?;

    let note = format!("Peminjaman otomatis disetujui (No. {})", draft.loan_number);
    let histories: Vec<HistoryInsert> = locked
        .iter()
        .map(|u| HistoryInsert {
            unit_id: u.id,
            transaction_type_id: tx_loan_out_id,
            previous_condition_id: None,
            new_condition_id: None,
            previous_status_id: Some(u.status_id),
            new_status_id: Some(loaned_id),
            note: note.clone(),
            changed_by_id: draft.requester_id,
        })
        .collect();
    repo::history_queries::insert_histories_batch(tx, &histories).await?;
    Ok(loan_id)
}

async fn create_in_tx(
    tx: &mut PgConnection,
    today: NaiveDate,
    requester_id: Uuid,
    expected_return_date: NaiveDate,
    purpose: &str,
    unit_ids: &[Uuid],
) -> Result<InventoryLoanDto, AppError> {
    let loan_pending_id =
        repo::loan_commands::fetch_system_status_id(tx, InventoryStatusKey::LoanPending).await?;
    let locked = lock_and_validate_units(tx, unit_ids).await?;
    let loan_number = repo::loan_commands::allocate_loan_number(tx, today).await?;
    let workflow_id = repo::loan_commands::find_active_loan_workflow_id(tx).await?;
    let draft = LoanDraft {
        loan_number: &loan_number,
        requester_id,
        expected_return_date,
        purpose,
        unit_ids,
    };
    let loan_id = match workflow_id {
        Some(wf_id) => create_pending_loan(tx, wf_id, loan_pending_id, &draft).await?,
        None => create_auto_approved_loan(tx, &draft, &locked).await?,
    };
    repo::loan_queries::get_loan(tx, loan_id)
        .await?
        .ok_or_else(|| AppError::internal("created loan missing after insert"))
}

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    tz: Tz,
    requester_id: Uuid,
    input: CreateLoanInput,
) -> Result<InventoryLoanDto, AppError> {
    let purpose = input.purpose.trim().to_owned();
    if purpose.is_empty() {
        return Err(AppError::bad_request("Tujuan peminjaman wajib diisi"));
    }
    validate_unique_unit_ids(&input.unit_ids)?;
    let today = today_jakarta(tz);
    let mut tx = pool.begin().await?;
    let dto = create_in_tx(
        &mut tx,
        today,
        requester_id,
        input.expected_return_date,
        &purpose,
        &input.unit_ids,
    )
    .await?;
    tx.commit().await?;
    Ok(dto)
}
