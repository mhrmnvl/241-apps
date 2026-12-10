use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{LatestPayslipPeriodDto, PayslipLineDto, PayslipRunRefDto};
use crate::modules::payroll::domain::{
    AttendanceDriver, PayrollRunKind, PayrollRunStatus, PayslipAttendance, SalaryComponentType,
};

#[derive(FromRow)]
struct PayslipDetailRow {
    id: Uuid,
    user_id: Uuid,
    gross_amount: i64,
    deduction_amount: i64,
    net_amount: i64,
    present_days: i32,
    absent_days: i32,
    late_count: i32,
    late_minutes: i32,
    early_leave_count: i32,
    leave_days: i32,
    official_duty_days: i32,
    run_id: Uuid,
    run_year: i32,
    run_month: i32,
    run_kind: String,
    run_status: String,
}

#[derive(FromRow)]
struct PayslipLineRow {
    component_code: String,
    component_name: String,
    component_type: String,
    amount: i64,
    driver: Option<String>,
    driver_count: Option<i32>,
    rate: Option<i64>,
}

#[derive(FromRow)]
pub(super) struct PayslipSummaryRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub gross_amount: i64,
    pub deduction_amount: i64,
    pub net_amount: i64,
}

pub(super) struct PayslipHeaderRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub run: PayslipRunRefDto,
    pub attendance: PayslipAttendance,
    pub gross: i64,
    pub deductions: i64,
    pub net: i64,
}

fn parse_header(row: &PayslipDetailRow) -> Result<PayslipHeaderRecord, AppError> {
    Ok(PayslipHeaderRecord {
        id: row.id,
        user_id: row.user_id,
        run: PayslipRunRefDto {
            id: row.run_id,
            year: row.run_year,
            month: row.run_month,
            kind: PayrollRunKind::parse_db(&row.run_kind)?,
            status: PayrollRunStatus::parse_db(&row.run_status)?,
        },
        attendance: PayslipAttendance {
            present_days: row.present_days,
            absent_days: row.absent_days,
            late_count: row.late_count,
            late_minutes: row.late_minutes,
            early_leave_count: row.early_leave_count,
            leave_days: row.leave_days,
            official_duty_days: row.official_duty_days,
        },
        gross: row.gross_amount,
        deductions: row.deduction_amount,
        net: row.net_amount,
    })
}

fn parse_line(row: PayslipLineRow) -> Result<PayslipLineDto, AppError> {
    Ok(PayslipLineDto {
        component_code: row.component_code,
        component_name: row.component_name,
        component_type: SalaryComponentType::parse_db(&row.component_type)?,
        amount: row.amount,
        driver: row
            .driver
            .as_deref()
            .map(AttendanceDriver::parse_db)
            .transpose()?,
        driver_count: row.driver_count,
        rate: row.rate,
    })
}

pub(super) async fn find_own_approved(
    pool: &PgPool,
    user_id: Uuid,
    year: Option<i32>,
    month: Option<i32>,
) -> Result<Option<PayslipHeaderRecord>, AppError> {
    let row: Option<PayslipDetailRow> = sqlx::query_as(
        "SELECT p.id, p.user_id, p.gross_amount, p.deduction_amount, p.net_amount, \
                p.present_days, p.absent_days, p.late_count, p.late_minutes, \
                p.early_leave_count, p.leave_days, p.official_duty_days, \
                r.id AS run_id, r.year AS run_year, r.month AS run_month, \
                r.kind AS run_kind, r.status AS run_status \
         FROM payslips p JOIN payroll_runs r ON r.id = p.payroll_run_id \
         WHERE p.user_id = $1 AND p.deleted_at IS NULL AND r.deleted_at IS NULL \
           AND r.status = 'APPROVED' AND ($2::int IS NULL OR r.year = $2) \
           AND ($3::int IS NULL OR r.month = $3) \
         ORDER BY r.year DESC, r.month DESC, \
                  CASE WHEN r.kind = 'ADJUSTMENT' THEN 1 ELSE 0 END DESC, \
                  r.sequence DESC, r.id ASC LIMIT 1",
    )
    .bind(user_id)
    .bind(year)
    .bind(month)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_header).transpose()
}

pub(super) async fn find_latest_own_period(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<LatestPayslipPeriodDto>, AppError> {
    let row: Option<(i32, i32)> = sqlx::query_as(
        "SELECT r.year, r.month FROM payslips p JOIN payroll_runs r ON r.id = p.payroll_run_id \
         WHERE p.user_id = $1 AND p.deleted_at IS NULL AND r.deleted_at IS NULL \
           AND r.status = 'APPROVED' \
         ORDER BY r.year DESC, r.month DESC, \
                  CASE WHEN r.kind = 'ADJUSTMENT' THEN 1 ELSE 0 END DESC, \
                  r.sequence DESC, r.id ASC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(year, month)| LatestPayslipPeriodDto { year, month }))
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<PayslipHeaderRecord>, AppError> {
    let row: Option<PayslipDetailRow> = sqlx::query_as(
        "SELECT p.id, p.user_id, p.gross_amount, p.deduction_amount, p.net_amount, \
                p.present_days, p.absent_days, p.late_count, p.late_minutes, \
                p.early_leave_count, p.leave_days, p.official_duty_days, \
                r.id AS run_id, r.year AS run_year, r.month AS run_month, \
                r.kind AS run_kind, r.status AS run_status \
         FROM payslips p JOIN payroll_runs r ON r.id = p.payroll_run_id \
         WHERE p.id = $1 AND p.deleted_at IS NULL AND r.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_header).transpose()
}

pub(super) async fn find_lines(
    pool: &PgPool,
    payslip_id: Uuid,
) -> Result<Vec<PayslipLineDto>, AppError> {
    let rows: Vec<PayslipLineRow> = sqlx::query_as(
        "SELECT component_code, component_name, component_type, amount, driver, driver_count, rate \
         FROM payslip_lines WHERE payslip_id = $1 \
         ORDER BY CASE component_type WHEN 'BASE' THEN 1 WHEN 'ALLOWANCE' THEN 2 \
                  WHEN 'ATTENDANCE_DRIVEN' THEN 3 WHEN 'DEDUCTION' THEN 4 ELSE 5 END, \
                  component_code ASC, id ASC",
    )
    .bind(payslip_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(parse_line).collect()
}

pub(super) async fn find_by_run(
    pool: &PgPool,
    run_id: Uuid,
) -> Result<Vec<PayslipSummaryRow>, AppError> {
    Ok(sqlx::query_as(
        "SELECT p.id, p.user_id, p.gross_amount, p.deduction_amount, p.net_amount \
         FROM payslips p JOIN payroll_runs r ON r.id = p.payroll_run_id \
         WHERE p.payroll_run_id = $1 AND p.deleted_at IS NULL AND r.deleted_at IS NULL \
         ORDER BY p.id ASC",
    )
    .bind(run_id)
    .fetch_all(pool)
    .await?)
}
