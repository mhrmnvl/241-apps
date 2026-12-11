use jiff::Timestamp;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{
    CopyCondition, CopyStatus, normalize_optional, require_non_empty,
};
use crate::modules::circulation::domain::{
    FineReason, LoanSettlement, LoanStatus, ReturnCondition, compute_overdue_days,
    compute_overdue_fine,
};
use crate::modules::circulation::repo::{commands, fines_repo, locks, queries};
use crate::modules::policy::domain::BorrowerType;
use crate::modules::policy::get_policy_tx;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReturnLoanInput {
    pub return_condition: ReturnCondition,
    pub damage_fee_rupiah: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReturnByCodeInput {
    pub copy_code: String,
    pub return_condition: ReturnCondition,
    pub damage_fee_rupiah: Option<i64>,
    pub notes: Option<String>,
}

pub async fn return_by_code(
    pool: &PgPool,
    tz: &TimeZone,
    copy_code: &str,
    returned_by: Uuid,
    input: ReturnLoanInput,
) -> Result<LoanSettlement, AppError> {
    let code = require_non_empty(copy_code, "Kode eksemplar")?;
    let loan_id = queries::find_active_id_by_copy_code(pool, &code).await?;
    return_loan(pool, tz, loan_id, returned_by, input).await
}

async fn record_return_fines(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    loan_id: Uuid,
    borrower_user_id: Uuid,
    overdue_days: i32,
    overdue_fee: i64,
    input: &ReturnLoanInput,
) -> Result<Vec<crate::modules::circulation::domain::LoanFine>, AppError> {
    let mut fines = Vec::new();
    if overdue_fee > 0 {
        fines.push(
            fines_repo::insert_fine(
                tx,
                loan_id,
                borrower_user_id,
                FineReason::Overdue,
                overdue_days,
                overdue_fee,
            )
            .await?,
        );
    }
    if input.return_condition == ReturnCondition::Damaged
        && let Some(damage_fee) = input.damage_fee_rupiah.filter(|fee| *fee > 0)
    {
        fines.push(
            fines_repo::insert_fine(
                tx,
                loan_id,
                borrower_user_id,
                FineReason::DamagedBook,
                0,
                damage_fee,
            )
            .await?,
        );
    }
    Ok(fines)
}

pub async fn return_loan(
    pool: &PgPool,
    tz: &TimeZone,
    loan_id: Uuid,
    returned_by: Uuid,
    input: ReturnLoanInput,
) -> Result<LoanSettlement, AppError> {
    if input.damage_fee_rupiah.is_some_and(|fee| fee < 0) {
        return Err(AppError::bad_request("Biaya kerusakan tidak boleh negatif"));
    }
    let notes = normalize_optional(input.notes.clone());
    let now = Timestamp::now();
    let today = jakarta_date(now, tz);

    let mut tx = pool.begin().await?;
    let locked = locks::lock_loan_by_id(&mut tx, loan_id).await?;
    if locked.status != LoanStatus::Active.as_db() {
        return Err(AppError::conflict(
            "LOAN_NOT_ACTIVE",
            "Peminjaman sudah ditutup",
        ));
    }
    let policy = get_policy_tx(&mut tx, BorrowerType::from_db(&locked.borrower_type)?).await?;
    let overdue_days = compute_overdue_days(locked.due_date, now, tz);
    let overdue_fee = compute_overdue_fine(overdue_days, policy.daily_fine_rupiah);

    commands::mark_returned(
        &mut tx,
        locked.id,
        now,
        input.return_condition,
        returned_by,
        notes.as_deref(),
    )
    .await?;

    let (copy_status, copy_condition) = match input.return_condition {
        ReturnCondition::Good => (CopyStatus::Available, CopyCondition::Good),
        ReturnCondition::Damaged => (CopyStatus::Maintenance, CopyCondition::Damaged),
    };
    commands::update_copy_state(&mut tx, locked.copy_id, copy_status, Some(copy_condition)).await?;
    let fines = record_return_fines(
        &mut tx,
        locked.id,
        locked.borrower_user_id,
        overdue_days,
        overdue_fee,
        &input,
    )
    .await?;
    tx.commit().await?;

    let loan = queries::find_by_id(pool, loan_id, today).await?;
    Ok(LoanSettlement { loan, fines })
}
