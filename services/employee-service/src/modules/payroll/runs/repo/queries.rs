use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::http::dto::PayrollRunTotalsDto;
use crate::modules::payroll::domain::{PayrollRunKind, PayrollRunStatus};

#[derive(FromRow)]
pub(super) struct RunBaseRow {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: String,
    pub sequence: i32,
    pub status: String,
    pub rounding_rule: String,
    pub note: Option<String>,
    pub created_by_id: Uuid,
    pub submitted_by_id: Option<Uuid>,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub approved_by_id: Option<Uuid>,
    pub approved_at: Option<jiff_sqlx::Timestamp>,
    pub created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct RunWithTotalsRow {
    #[sqlx(flatten)]
    base: RunBaseRow,
    employee_count: i64,
    gross_total: i64,
    deduction_total: i64,
    net_total: i64,
}

#[derive(FromRow)]
struct RunTotalsRow {
    employee_count: i64,
    gross_total: i64,
    deduction_total: i64,
    net_total: i64,
}

pub(in super::super) struct RunWithTotalsRecord {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    pub rounding_rule: String,
    pub note: Option<String>,
    pub created_by_id: Uuid,
    pub submitted_by_id: Option<Uuid>,
    pub submitted_at: Option<Timestamp>,
    pub approved_by_id: Option<Uuid>,
    pub approved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub totals: PayrollRunTotalsDto,
}

pub(in super::super) struct RunHeaderRecord {
    pub year: i32,
    pub month: i32,
    pub status: PayrollRunStatus,
}

pub(super) fn from_base_and_totals(
    row: RunBaseRow,
    totals: PayrollRunTotalsDto,
) -> Result<RunWithTotalsRecord, AppError> {
    Ok(RunWithTotalsRecord {
        id: row.id,
        year: row.year,
        month: row.month,
        kind: PayrollRunKind::parse_db(&row.kind)?,
        sequence: row.sequence,
        status: PayrollRunStatus::parse_db(&row.status)?,
        rounding_rule: row.rounding_rule,
        note: row.note,
        created_by_id: row.created_by_id,
        submitted_by_id: row.submitted_by_id,
        submitted_at: row.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
        approved_by_id: row.approved_by_id,
        approved_at: row.approved_at.map(jiff_sqlx::Timestamp::to_jiff),
        created_at: row.created_at.to_jiff(),
        totals,
    })
}

fn from_totals_row(row: RunWithTotalsRow) -> Result<RunWithTotalsRecord, AppError> {
    from_base_and_totals(
        row.base,
        PayrollRunTotalsDto {
            employee_count: row.employee_count,
            gross: row.gross_total,
            deductions: row.deduction_total,
            net: row.net_total,
        },
    )
}

pub(in super::super) async fn list_runs(
    pool: &PgPool,
    year: Option<i32>,
    status: Option<PayrollRunStatus>,
) -> Result<Vec<RunWithTotalsRecord>, AppError> {
    let rows: Vec<RunWithTotalsRow> = sqlx::query_as(
        "SELECT r.id, r.year, r.month, r.kind, r.sequence, r.status, \
                r.rounding_rule, r.note, r.created_by_id, r.submitted_by_id, \
                r.submitted_at, r.approved_by_id, r.approved_at, r.created_at, \
                COUNT(p.id)::BIGINT AS employee_count, \
                COALESCE(SUM(p.gross_amount), 0)::BIGINT AS gross_total, \
                COALESCE(SUM(p.deduction_amount), 0)::BIGINT AS deduction_total, \
                COALESCE(SUM(p.net_amount), 0)::BIGINT AS net_total \
         FROM payroll_runs r \
         LEFT JOIN payslips p ON p.payroll_run_id = r.id AND p.deleted_at IS NULL \
         WHERE r.deleted_at IS NULL \
           AND ($1::int IS NULL OR r.year = $1) \
           AND ($2::text IS NULL OR r.status = $2) \
         GROUP BY r.id \
         ORDER BY r.year DESC, r.month DESC, \
                  CASE WHEN r.kind = 'ADJUSTMENT' THEN 1 ELSE 0 END DESC, \
                  r.sequence DESC, r.id ASC",
    )
    .bind(year)
    .bind(status.map(PayrollRunStatus::as_str))
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(from_totals_row).collect()
}

pub(in super::super) async fn find_run_with_totals(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<RunWithTotalsRecord>, AppError> {
    let row: Option<RunWithTotalsRow> = sqlx::query_as(
        "SELECT r.id, r.year, r.month, r.kind, r.sequence, r.status, \
                r.rounding_rule, r.note, r.created_by_id, r.submitted_by_id, \
                r.submitted_at, r.approved_by_id, r.approved_at, r.created_at, \
                COUNT(p.id)::BIGINT AS employee_count, \
                COALESCE(SUM(p.gross_amount), 0)::BIGINT AS gross_total, \
                COALESCE(SUM(p.deduction_amount), 0)::BIGINT AS deduction_total, \
                COALESCE(SUM(p.net_amount), 0)::BIGINT AS net_total \
         FROM payroll_runs r \
         LEFT JOIN payslips p ON p.payroll_run_id = r.id AND p.deleted_at IS NULL \
         WHERE r.id = $1 AND r.deleted_at IS NULL \
         GROUP BY r.id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(from_totals_row).transpose()
}

pub(in super::super) async fn find_run_header(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<RunHeaderRecord>, AppError> {
    let row: Option<(i32, i32, String)> = sqlx::query_as(
        "SELECT year, month, status FROM payroll_runs WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(|(year, month, status)| {
        Ok(RunHeaderRecord {
            year,
            month,
            status: PayrollRunStatus::parse_db(&status)?,
        })
    })
    .transpose()
}

pub(in super::super) async fn has_active_original(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM payroll_runs \
         WHERE year = $1 AND month = $2 AND kind = 'ORIGINAL' AND deleted_at IS NULL)",
    )
    .bind(year)
    .bind(month)
    .fetch_one(pool)
    .await?)
}

pub(super) async fn fetch_run_totals_tx(
    tx: &mut Transaction<'_, Postgres>,
    run_id: Uuid,
) -> Result<PayrollRunTotalsDto, AppError> {
    let row: RunTotalsRow = sqlx::query_as(
        "SELECT COUNT(*)::BIGINT AS employee_count, \
                COALESCE(SUM(gross_amount), 0)::BIGINT AS gross_total, \
                COALESCE(SUM(deduction_amount), 0)::BIGINT AS deduction_total, \
                COALESCE(SUM(net_amount), 0)::BIGINT AS net_total \
         FROM payslips WHERE payroll_run_id = $1 AND deleted_at IS NULL",
    )
    .bind(run_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(PayrollRunTotalsDto {
        employee_count: row.employee_count,
        gross: row.gross_total,
        deductions: row.deduction_total,
        net: row.net_total,
    })
}
