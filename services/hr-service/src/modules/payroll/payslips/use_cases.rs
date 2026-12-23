use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::repo::{self, PayslipHeaderRecord};
use super::{
    LatestPayslipPeriodDto, MyPayslipQuery, PayslipDetailDto, PayslipEmployeeDto, PayslipSummaryDto,
};
use crate::modules::payroll::audit::{
    ACTION_PAYSLIP_READ, ACTION_PAYSLIP_READ_OWN, record_payroll_audit,
};
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::HrState;

fn employee_dto(user_id: Uuid, profile: Option<&ProfileSummary>) -> PayslipEmployeeDto {
    PayslipEmployeeDto {
        user_id,
        display_name: profile.map(|p| p.name.clone()),
        username: profile.map_or_else(String::new, |p| p.username.clone()),
    }
}

async fn hydrate_detail(
    state: &HrState,
    header: PayslipHeaderRecord,
) -> Result<PayslipDetailDto, AppError> {
    let lines = repo::find_lines(&state.pool, header.id).await?;
    let profiles = state
        .profile_lookup
        .find_by_user_ids(&[header.user_id])
        .await?;
    let employee = employee_dto(header.user_id, profiles.get(&header.user_id));
    Ok(PayslipDetailDto {
        id: header.id,
        run: header.run,
        employee,
        attendance: header.attendance,
        lines,
        gross: header.gross,
        deductions: header.deductions,
        net: header.net,
    })
}

pub(super) async fn get_mine(
    state: &HrState,
    user_id: Uuid,
    query: MyPayslipQuery,
) -> Result<PayslipDetailDto, AppError> {
    let header = repo::find_own_approved(&state.pool, user_id, query.year, query.month)
        .await?
        .ok_or_else(|| {
            AppError::not_found("Belum ada slip gaji yang disetujui untuk periode ini")
        })?;
    let detail = hydrate_detail(state, header).await?;
    let user_str = user_id.to_string();
    let slip_id_str = detail.id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_PAYSLIP_READ_OWN,
        Some(&user_str),
        Some(&slip_id_str),
        json!({
            "runId": detail.run.id,
            "year": detail.run.year,
            "month": detail.run.month,
        }),
    )
    .await;
    Ok(detail)
}

pub(super) async fn get_latest_period(
    state: &HrState,
    user_id: Uuid,
) -> Result<Option<LatestPayslipPeriodDto>, AppError> {
    repo::find_latest_own_period(&state.pool, user_id).await
}

pub(super) async fn get_by_id(
    state: &HrState,
    id: Uuid,
    actor_id: Uuid,
) -> Result<PayslipDetailDto, AppError> {
    let header = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Slip gaji tidak ditemukan"))?;
    let detail = hydrate_detail(state, header).await?;
    let actor_str = actor_id.to_string();
    let slip_id_str = id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_PAYSLIP_READ,
        Some(&actor_str),
        Some(&slip_id_str),
        json!({
            "owner": detail.employee.user_id,
            "runId": detail.run.id,
        }),
    )
    .await;
    Ok(detail)
}

pub(super) async fn list_for_run(
    state: &HrState,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<Vec<PayslipSummaryDto>, AppError> {
    let rows = repo::find_by_run(&state.pool, run_id).await?;
    let user_ids: Vec<Uuid> = rows.iter().map(|r| r.user_id).collect();
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    let mut summaries: Vec<PayslipSummaryDto> = rows
        .into_iter()
        .map(|row| PayslipSummaryDto {
            id: row.id,
            employee: employee_dto(row.user_id, profiles.get(&row.user_id)),
            gross: row.gross_amount,
            deductions: row.deduction_amount,
            net: row.net_amount,
        })
        .collect();
    summaries.sort_by(|a, b| {
        let a_name = a
            .employee
            .display_name
            .as_deref()
            .unwrap_or("")
            .to_lowercase();
        let b_name = b
            .employee
            .display_name
            .as_deref()
            .unwrap_or("")
            .to_lowercase();
        a_name.cmp(&b_name).then_with(|| a.id.cmp(&b.id))
    });
    let actor_str = actor_id.to_string();
    let run_id_str = run_id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_PAYSLIP_READ,
        Some(&actor_str),
        Some(&run_id_str),
        json!({
            "scope": "run",
            "count": summaries.len(),
        }),
    )
    .await;
    Ok(summaries)
}
