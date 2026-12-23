use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use uuid::Uuid;

use super::enums::{AttendanceDriver, SalaryComponentType};
use super::models::{
    ComposedPayslip, ComposedPayslipLine, EffectiveAssignment, PayslipAttendance, PayslipNetChange,
    PayslipNetSnapshot, PreviousDraftComparison,
};
use crate::modules::payroll::error::PayrollHttpError;
use crate::platform::presence_lookup::MonthlyPresenceSummary;

pub fn blank_presence_summary(user_id: Uuid) -> MonthlyPresenceSummary {
    MonthlyPresenceSummary {
        user_id,
        present_days: 0,
        absent_days: 0,
        late_count: 0,
        late_minutes: 0,
        early_leave_count: 0,
        leave_days: 0,
        official_duty_days: 0,
    }
}

fn compute_driven_amount(
    code: &str,
    driver: AttendanceDriver,
    rate: Option<i64>,
    summary: &MonthlyPresenceSummary,
) -> Result<(i64, i32, i64), PayrollHttpError> {
    let unit_rate = rate.ok_or_else(|| {
        PayrollHttpError::unprocessable(
            "MISSING_RATE",
            format!("Komponen {code} belum memiliki tarif"),
        )
    })?;
    if unit_rate < 0 {
        return Err(PayrollHttpError::unprocessable(
            "INVALID_RATE",
            "Tarif komponen gaji tidak boleh negatif",
        ));
    }
    let count = driver.count_from(summary);
    if count < 0 {
        return Err(PayrollHttpError::unprocessable(
            "INVALID_ATTENDANCE_COUNT",
            "Jumlah kehadiran tidak boleh negatif",
        ));
    }
    let total = unit_rate.checked_mul(i64::from(count)).ok_or_else(|| {
        PayrollHttpError::unprocessable(
            "PAYROLL_OVERFLOW",
            "Nilai gaji terlalu besar untuk dihitung. Periksa nominal komponen gaji.",
        )
    })?;
    Ok((total, count, unit_rate))
}

fn compose_line(
    assignment: &EffectiveAssignment,
    summary: &MonthlyPresenceSummary,
) -> Result<ComposedPayslipLine, PayrollHttpError> {
    let (amount, driver_count, rate) = if let Some(driver) = assignment.driver {
        let (total, count, unit_rate) =
            compute_driven_amount(&assignment.component_code, driver, assignment.rate, summary)?;
        (total, Some(count), Some(unit_rate))
    } else {
        let fixed = assignment.amount.ok_or_else(|| {
            PayrollHttpError::unprocessable(
                "MISSING_AMOUNT",
                format!(
                    "Komponen {} belum memiliki nominal",
                    assignment.component_code
                ),
            )
        })?;
        if fixed < 0 {
            return Err(PayrollHttpError::unprocessable(
                "INVALID_AMOUNT",
                "Nominal komponen gaji tidak boleh negatif",
            ));
        }
        (fixed, None, None)
    };
    Ok(ComposedPayslipLine {
        component_id: Some(assignment.component_id),
        component_code: assignment.component_code.clone(),
        component_name: assignment.component_name.clone(),
        component_type: assignment.component_type,
        amount,
        driver: assignment.driver,
        driver_count,
        rate,
    })
}

pub fn compose_payslip(
    user_id: Uuid,
    assignments: &[EffectiveAssignment],
    summary: &MonthlyPresenceSummary,
) -> Result<ComposedPayslip, PayrollHttpError> {
    let mut lines = Vec::with_capacity(assignments.len());
    let mut gross: i64 = 0;
    let mut deductions: i64 = 0;
    for assignment in assignments {
        let line = compose_line(assignment, summary)?;
        if line.component_type == SalaryComponentType::Deduction {
            deductions = deductions.checked_add(line.amount).ok_or_else(|| {
                PayrollHttpError::unprocessable(
                    "PAYROLL_OVERFLOW",
                    "Nilai gaji terlalu besar untuk dihitung. Periksa nominal komponen gaji.",
                )
            })?;
        } else {
            gross = gross.checked_add(line.amount).ok_or_else(|| {
                PayrollHttpError::unprocessable(
                    "PAYROLL_OVERFLOW",
                    "Nilai gaji terlalu besar untuk dihitung. Periksa nominal komponen gaji.",
                )
            })?;
        }
        lines.push(line);
    }
    let net = gross.checked_sub(deductions).ok_or_else(|| {
        PayrollHttpError::unprocessable(
            "PAYROLL_OVERFLOW",
            "Nilai gaji terlalu besar untuk dihitung. Periksa nominal komponen gaji.",
        )
    })?;
    Ok(ComposedPayslip {
        user_id,
        gross,
        deductions,
        net,
        attendance: PayslipAttendance::from(summary),
        lines,
    })
}

pub fn compare_previous_draft<S: BuildHasher>(
    before: &[PayslipNetSnapshot],
    after: &[ComposedPayslip],
    roster_names: &HashMap<Uuid, String, S>,
) -> PreviousDraftComparison {
    let previous_by_user: HashMap<Uuid, &PayslipNetSnapshot> =
        before.iter().map(|row| (row.user_id, row)).collect();
    let after_users: HashSet<Uuid> = after.iter().map(|p| p.user_id).collect();
    let previous_total = before
        .iter()
        .fold(0_i64, |acc, row| acc.saturating_add(row.net));
    let mut changed_payslips = Vec::new();
    for payslip in after {
        let previous = previous_by_user.get(&payslip.user_id).copied();
        let previous_net = previous.map_or(0, |row| row.net);
        if previous_net == payslip.net {
            continue;
        }
        let display_name = roster_names
            .get(&payslip.user_id)
            .cloned()
            .or_else(|| previous.and_then(|row| row.display_name.clone()));
        changed_payslips.push(PayslipNetChange {
            user_id: payslip.user_id,
            display_name,
            previous_net,
            current_net: payslip.net,
        });
    }
    for row in before {
        if after_users.contains(&row.user_id) || row.net == 0 {
            continue;
        }
        let display_name = roster_names
            .get(&row.user_id)
            .cloned()
            .or_else(|| row.display_name.clone());
        changed_payslips.push(PayslipNetChange {
            user_id: row.user_id,
            display_name,
            previous_net: row.net,
            current_net: 0,
        });
    }
    PreviousDraftComparison {
        net: previous_total,
        changed_payslips,
    }
}
