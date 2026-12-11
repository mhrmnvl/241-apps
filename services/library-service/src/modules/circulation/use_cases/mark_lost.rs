use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{CopyCondition, CopyStatus, normalize_optional};
use crate::modules::circulation::domain::{FineReason, LoanSettlement, LoanStatus};
use crate::modules::circulation::repo::{commands, fines_repo, locks, queries};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MarkLostInput {
    pub replacement_amount_rupiah: Option<i64>,
    pub notes: Option<String>,
}

pub async fn mark_loan_lost(
    pool: &PgPool,
    tz: &TimeZone,
    loan_id: Uuid,
    handled_by: Uuid,
    input: MarkLostInput,
) -> Result<LoanSettlement, AppError> {
    if input.replacement_amount_rupiah.is_some_and(|amt| amt < 0) {
        return Err(AppError::bad_request(
            "Biaya ganti rugi tidak boleh negatif",
        ));
    }
    let notes = normalize_optional(input.notes);
    let mut tx = pool.begin().await?;
    let locked = locks::lock_loan_by_id(&mut tx, loan_id).await?;
    if locked.status != LoanStatus::Active.as_db() {
        return Err(AppError::conflict(
            "LOAN_NOT_ACTIVE",
            "Peminjaman sudah ditutup",
        ));
    }

    commands::mark_lost_row(&mut tx, locked.id, handled_by, notes.as_deref()).await?;
    commands::update_copy_state(
        &mut tx,
        locked.copy_id,
        CopyStatus::Retired,
        Some(CopyCondition::Lost),
    )
    .await?;

    let mut fines = Vec::new();
    if let Some(amount) = input.replacement_amount_rupiah.filter(|amt| *amt > 0) {
        fines.push(
            fines_repo::insert_fine(
                &mut tx,
                locked.id,
                locked.borrower_user_id,
                FineReason::LostBook,
                0,
                amount,
            )
            .await?,
        );
    }

    tx.commit().await?;
    let loan = queries::find_by_id(pool, loan_id, today_jakarta(tz)).await?;
    Ok(LoanSettlement { loan, fines })
}
