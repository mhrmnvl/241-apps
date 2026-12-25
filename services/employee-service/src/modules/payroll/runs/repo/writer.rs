use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::payroll::domain::{AttendanceDriver, ComposedPayslip};

pub(super) async fn insert_payslips_tx(
    tx: &mut Transaction<'_, Postgres>,
    run_id: Uuid,
    payslips: &[ComposedPayslip],
) -> Result<(), AppError> {
    for p in payslips {
        let slip_id: Uuid = sqlx::query_scalar(
            "INSERT INTO payslips (payroll_run_id, user_id, gross_amount, deduction_amount, \
             net_amount, present_days, absent_days, late_count, late_minutes, \
             early_leave_count, leave_days, official_duty_days) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) RETURNING id",
        )
        .bind(run_id)
        .bind(p.user_id)
        .bind(p.gross)
        .bind(p.deductions)
        .bind(p.net)
        .bind(p.attendance.present_days)
        .bind(p.attendance.absent_days)
        .bind(p.attendance.late_count)
        .bind(p.attendance.late_minutes)
        .bind(p.attendance.early_leave_count)
        .bind(p.attendance.leave_days)
        .bind(p.attendance.official_duty_days)
        .fetch_one(&mut **tx)
        .await?;
        for line in &p.lines {
            sqlx::query(
                "INSERT INTO payslip_lines (payslip_id, component_id, component_code, \
                 component_name, component_type, amount, driver, driver_count, rate) \
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
            )
            .bind(slip_id)
            .bind(line.component_id)
            .bind(&line.component_code)
            .bind(&line.component_name)
            .bind(line.component_type.as_str())
            .bind(line.amount)
            .bind(line.driver.map(AttendanceDriver::as_str))
            .bind(line.driver_count)
            .bind(line.rate)
            .execute(&mut **tx)
            .await?;
        }
    }
    Ok(())
}
