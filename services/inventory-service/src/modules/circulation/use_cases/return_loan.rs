use std::collections::{HashMap, HashSet};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::circulation::domain::{
    InventoryLoanDto, ReturnLoanItemInput, validate_return_item_coverage,
};
use crate::modules::circulation::repo;
use crate::modules::circulation::repo::history_queries::HistoryInsert;
use crate::modules::circulation::repo::loan_commands::LockedUnit;
use crate::modules::circulation::repo::return_commands::{LockedLoan, ReturnItemUpdate};
use crate::modules::reference_data::domain::{InventoryStatusKey, optional_trimmed_len};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLoanInput {
    pub items: Vec<ReturnLoanItemInput>,
}

struct ReturnSystemRefs {
    loan_approved: Uuid,
    loan_returned: Uuid,
    available: Uuid,
    tx_loan_in: Uuid,
}

async fn load_return_refs(tx: &mut PgConnection) -> Result<ReturnSystemRefs, AppError> {
    Ok(ReturnSystemRefs {
        loan_approved: repo::loan_commands::fetch_system_status_id(
            tx,
            InventoryStatusKey::LoanApproved,
        )
        .await?,
        loan_returned: repo::loan_commands::fetch_system_status_id(
            tx,
            InventoryStatusKey::LoanReturned,
        )
        .await?,
        available: repo::loan_commands::fetch_system_status_id(tx, InventoryStatusKey::Available)
            .await?,
        tx_loan_in: repo::loan_commands::fetch_transaction_type_id(tx, "TX-LOAN-IN").await?,
    })
}

fn normalize_items(
    mut items: Vec<ReturnLoanItemInput>,
) -> Result<Vec<ReturnLoanItemInput>, AppError> {
    if items.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_RETURN_ITEMS",
            "Daftar unit pengembalian wajib diisi",
        ));
    }
    let mut seen = HashSet::with_capacity(items.len());
    for item in &mut items {
        if !seen.insert(item.unit_id) {
            return Err(AppError::bad_request_code(
                "INVALID_RETURN_ITEMS",
                "Daftar unit pengembalian tidak boleh mengandung duplikat",
            ));
        }
        item.notes = optional_trimmed_len("Catatan pengembalian", item.notes.take(), None)?;
    }
    Ok(items)
}

fn build_return_histories(
    items: &[ReturnLoanItemInput],
    locked_units: &[LockedUnit],
    refs: &ReturnSystemRefs,
    loan_number: &str,
    actor_id: Uuid,
) -> Vec<HistoryInsert> {
    let prev_map: HashMap<Uuid, (Uuid, Uuid)> = locked_units
        .iter()
        .map(|u| (u.id, (u.status_id, u.condition_id)))
        .collect();
    let fallback_note = format!("Pengembalian pinjaman (No. {loan_number})");
    items
        .iter()
        .map(|item| {
            let prev = prev_map.get(&item.unit_id).copied();
            HistoryInsert {
                unit_id: item.unit_id,
                transaction_type_id: refs.tx_loan_in,
                previous_condition_id: prev.map(|p| p.1),
                new_condition_id: Some(item.returned_condition_id),
                previous_status_id: prev.map(|p| p.0),
                new_status_id: Some(refs.available),
                note: item.notes.clone().unwrap_or_else(|| fallback_note.clone()),
                changed_by_id: actor_id,
            }
        })
        .collect()
}

async fn lock_and_validate_return(
    tx: &mut PgConnection,
    loan_id: Uuid,
    loan_approved_id: Uuid,
    items: &[ReturnLoanItemInput],
) -> Result<(LockedLoan, Vec<Uuid>), AppError> {
    let loan = repo::return_commands::lock_loan(tx, loan_id)
        .await?
        .ok_or_else(|| AppError::not_found("Data peminjaman tidak ditemukan"))?;
    if loan.actual_return_date.is_some() {
        return Err(AppError::bad_request_code(
            "LOAN_ALREADY_RETURNED",
            "Pinjaman ini sudah dikembalikan",
        ));
    }
    if loan.status_id != loan_approved_id {
        return Err(AppError::bad_request_code(
            "LOAN_NOT_RETURNABLE",
            "Pinjaman belum disetujui sehingga tidak dapat dikembalikan",
        ));
    }
    let expected_unit_ids = repo::return_commands::fetch_loan_item_unit_ids(tx, loan_id).await?;
    validate_return_item_coverage(&expected_unit_ids, items)?;
    let cond_ids: Vec<Uuid> = items
        .iter()
        .map(|i| i.returned_condition_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if !repo::return_commands::all_conditions_exist(tx, &cond_ids).await? {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kondisi pengembalian tidak ditemukan",
        ));
    }
    Ok((loan, expected_unit_ids))
}

async fn return_in_tx(
    tx: &mut PgConnection,
    today: Date,
    actor_id: Uuid,
    loan_id: Uuid,
    items: &[ReturnLoanItemInput],
) -> Result<InventoryLoanDto, AppError> {
    let refs = load_return_refs(tx).await?;
    let (loan, expected_unit_ids) =
        lock_and_validate_return(tx, loan_id, refs.loan_approved, items).await?;
    let locked_units = repo::return_commands::lock_units_by_ids(tx, &expected_unit_ids).await?;
    let updates: Vec<ReturnItemUpdate> = items
        .iter()
        .map(|i| ReturnItemUpdate {
            unit_id: i.unit_id,
            returned_condition_id: i.returned_condition_id,
            notes: i.notes.clone(),
        })
        .collect();
    repo::return_commands::apply_loan_return(
        tx,
        loan.id,
        refs.loan_returned,
        refs.available,
        today,
        &updates,
    )
    .await?;
    let histories =
        build_return_histories(items, &locked_units, &refs, &loan.loan_number, actor_id);
    repo::history_queries::insert_histories_batch(tx, &histories).await?;

    repo::loan_queries::get_loan(tx, loan.id)
        .await?
        .ok_or_else(|| AppError::internal("returned loan missing after update"))
}

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    tz: &TimeZone,
    actor_id: Uuid,
    loan_id: Uuid,
    input: ReturnLoanInput,
) -> Result<InventoryLoanDto, AppError> {
    let items = normalize_items(input.items)?;
    let today = today_jakarta(tz);
    let mut tx = pool.begin().await?;
    let dto = return_in_tx(&mut tx, today, actor_id, loan_id, &items).await?;
    tx.commit().await?;
    Ok(dto)
}
