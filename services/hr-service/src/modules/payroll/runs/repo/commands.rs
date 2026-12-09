use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::queries::{RunBaseRow, RunWithTotalsRecord, fetch_run_totals_tx, from_base_and_totals};
use super::writer::insert_payslips_tx;
use crate::modules::payroll::domain::{
    ComposedPayslip, PayrollRunKind, PayrollRunStatus, assert_approve_allowed,
    assert_recalculate_allowed, assert_submit_allowed,
};

pub(in super::super) struct CreateRunParams {
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub note: Option<String>,
    pub created_by: Uuid,
}

pub(in super::super) fn check_kind_availability(
    kind: PayrollRunKind,
    has_original: bool,
) -> Result<(), AppError> {
    match (kind, has_original) {
        (PayrollRunKind::Original, true) => Err(AppError::conflict(
            "ORIGINAL_EXISTS",
            "An ORIGINAL run already exists for this period. Create an adjustment run instead.",
        )),
        (PayrollRunKind::Adjustment, false) => Err(AppError::conflict(
            "ORIGINAL_MISSING",
            "No ORIGINAL run exists for this period, so an adjustment does not apply",
        )),
        _ => Ok(()),
    }
}

async fn lock_run_for_update(
    tx: &mut Transaction<'_, Postgres>,
    run_id: Uuid,
) -> Result<RunBaseRow, AppError> {
    sqlx::query_as(
        "SELECT id, year, month, kind, sequence, status, rounding_rule, note, \
                created_by, submitted_by, submitted_at, approved_by, approved_at, created_at \
         FROM payroll_runs WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(run_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Payroll run not found"))
}

pub(in super::super) async fn create_run_with_payslips(
    pool: &PgPool,
    params: CreateRunParams,
    payslips: &[ComposedPayslip],
) -> Result<RunWithTotalsRecord, AppError> {
    let mut tx = pool.begin().await?;
    let lock_key = format!("payroll-run:{}:{}", params.year, params.month);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await?;
    let has_orig: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM payroll_runs \
         WHERE year = $1 AND month = $2 AND kind = 'ORIGINAL' AND deleted_at IS NULL)",
    )
    .bind(params.year)
    .bind(params.month)
    .fetch_one(&mut *tx)
    .await?;
    check_kind_availability(params.kind, has_orig)?;
    let sequence: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(sequence), 0) + 1 FROM payroll_runs \
         WHERE year = $1 AND month = $2 AND kind = $3",
    )
    .bind(params.year)
    .bind(params.month)
    .bind(params.kind.as_str())
    .fetch_one(&mut *tx)
    .await?;
    let row: RunBaseRow = sqlx::query_as(
        "INSERT INTO payroll_runs (year, month, kind, sequence, note, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id, year, month, kind, sequence, status, \
         rounding_rule, note, created_by, submitted_by, submitted_at, approved_by, approved_at, created_at",
    )
    .bind(params.year)
    .bind(params.month)
    .bind(params.kind.as_str())
    .bind(sequence)
    .bind(&params.note)
    .bind(params.created_by)
    .fetch_one(&mut *tx)
    .await?;
    insert_payslips_tx(&mut tx, row.id, payslips).await?;
    let totals = fetch_run_totals_tx(&mut tx, row.id).await?;
    tx.commit().await?;
    from_base_and_totals(row, totals)
}

pub(in super::super) async fn replace_draft_payslips(
    pool: &PgPool,
    run_id: Uuid,
    payslips: &[ComposedPayslip],
) -> Result<(RunWithTotalsRecord, Vec<(Uuid, i64)>), AppError> {
    let mut tx = pool.begin().await?;
    let row = lock_run_for_update(&mut tx, run_id).await?;
    assert_recalculate_allowed(PayrollRunStatus::parse_db(&row.status)?)?;
    let before_nets: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT user_id, net_amount FROM payslips \
         WHERE payroll_run_id = $1 AND deleted_at IS NULL ORDER BY id ASC",
    )
    .bind(run_id)
    .fetch_all(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM payslips WHERE payroll_run_id = $1")
        .bind(run_id)
        .execute(&mut *tx)
        .await?;
    insert_payslips_tx(&mut tx, run_id, payslips).await?;
    sqlx::query("UPDATE payroll_runs SET updated_at = now() WHERE id = $1")
        .bind(run_id)
        .execute(&mut *tx)
        .await?;
    let totals = fetch_run_totals_tx(&mut tx, run_id).await?;
    tx.commit().await?;
    Ok((from_base_and_totals(row, totals)?, before_nets))
}

async fn transition_run_status(
    pool: &PgPool,
    run_id: Uuid,
    actor_id: Uuid,
    approve: bool,
) -> Result<RunWithTotalsRecord, AppError> {
    let mut tx = pool.begin().await?;
    let locked = lock_run_for_update(&mut tx, run_id).await?;
    let status = PayrollRunStatus::parse_db(&locked.status)?;
    let sql = if approve {
        assert_approve_allowed(status, locked.created_by, actor_id)?;
        "UPDATE payroll_runs SET status = 'APPROVED', approved_by = $2, approved_at = now(), \
         updated_at = now() WHERE id = $1 RETURNING id, year, month, kind, sequence, status, \
         rounding_rule, note, created_by, submitted_by, submitted_at, approved_by, approved_at, created_at"
    } else {
        assert_submit_allowed(status)?;
        "UPDATE payroll_runs SET status = 'SUBMITTED', submitted_by = $2, submitted_at = now(), \
         updated_at = now() WHERE id = $1 RETURNING id, year, month, kind, sequence, status, \
         rounding_rule, note, created_by, submitted_by, submitted_at, approved_by, approved_at, created_at"
    };
    let updated: RunBaseRow = sqlx::query_as(sql)
        .bind(run_id)
        .bind(actor_id)
        .fetch_one(&mut *tx)
        .await?;
    let totals = fetch_run_totals_tx(&mut tx, run_id).await?;
    tx.commit().await?;
    from_base_and_totals(updated, totals)
}

pub(in super::super) async fn transition_to_submitted(
    pool: &PgPool,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<RunWithTotalsRecord, AppError> {
    transition_run_status(pool, run_id, actor_id, false).await
}

pub(in super::super) async fn transition_to_approved(
    pool: &PgPool,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<RunWithTotalsRecord, AppError> {
    transition_run_status(pool, run_id, actor_id, true).await
}
