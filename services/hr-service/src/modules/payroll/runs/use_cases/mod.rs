pub(super) mod approve;
pub(super) mod create;
pub(super) mod list;
pub(super) mod recalculate;
pub(super) mod submit;

use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::http::dto::{PayrollActorDto, PayrollRunDto};
use super::repo::RunWithTotalsRecord;
use crate::modules::employees::list_roster_user_ids;
use crate::modules::payroll::assignments::find_effective_on;
use crate::modules::payroll::domain::{
    ComposedPayslip, EffectiveAssignment, blank_presence_summary, compose_payslip, period_end,
};
use crate::modules::payroll::error::PayrollHttpError;
use crate::platform::presence_lookup::MonthlyPresenceSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::HrState;

pub(super) struct ActiveRosterMember {
    pub user_id: Uuid,
    pub display_name: String,
}

pub(super) struct ComposedRunData {
    pub payslips: Vec<ComposedPayslip>,
    pub roster_names: HashMap<Uuid, String>,
}

pub(super) async fn load_active_roster(
    state: &HrState,
) -> Result<Vec<ActiveRosterMember>, AppError> {
    let user_ids = list_roster_user_ids(&state.pool).await?;
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    Ok(user_ids
        .into_iter()
        .filter_map(|uid| {
            let profile = profiles.get(&uid)?;
            if !profile.is_active {
                return None;
            }
            Some(ActiveRosterMember {
                user_id: uid,
                display_name: profile.name.clone(),
            })
        })
        .collect())
}

async fn resolve_assignments_by_user(
    state: &HrState,
    roster: &[ActiveRosterMember],
    user_ids: &[Uuid],
    year: i32,
    month: i32,
) -> Result<HashMap<Uuid, Vec<EffectiveAssignment>>, PayrollHttpError> {
    let month_u32 = u32::try_from(month).map_err(|_| {
        AppError::bad_request_code("INVALID_PERIOD", "Bulan penggajian tidak valid")
    })?;
    let on_date = period_end(year, month_u32)?;
    let assignments = find_effective_on(&state.pool, user_ids, on_date).await?;
    let mut by_user: HashMap<Uuid, Vec<EffectiveAssignment>> = HashMap::new();
    for item in assignments {
        by_user.entry(item.user_id).or_default().push(item);
    }
    let unconfigured: Vec<String> = roster
        .iter()
        .filter(|m| by_user.get(&m.user_id).is_none_or(Vec::is_empty))
        .map(|m| m.display_name.clone())
        .collect();
    if !unconfigured.is_empty() {
        return Err(PayrollHttpError::unprocessable_with_employees(
            "UNCONFIGURED_EMPLOYEES",
            "Ada pegawai yang belum memiliki komponen gaji",
            unconfigured,
        ));
    }
    Ok(by_user)
}

pub(super) async fn compose_for_roster(
    state: &HrState,
    roster: &[ActiveRosterMember],
    year: i32,
    month: i32,
) -> Result<ComposedRunData, PayrollHttpError> {
    let roster_names: HashMap<Uuid, String> = roster
        .iter()
        .map(|m| (m.user_id, m.display_name.clone()))
        .collect();
    if roster.is_empty() {
        return Ok(ComposedRunData {
            payslips: Vec::new(),
            roster_names,
        });
    }
    let user_ids: Vec<Uuid> = roster.iter().map(|m| m.user_id).collect();
    let by_user = resolve_assignments_by_user(state, roster, &user_ids, year, month).await?;
    let summaries = state
        .presence_lookup
        .summarize_month(&user_ids, year, month)
        .await?;
    let summary_map: HashMap<Uuid, MonthlyPresenceSummary> =
        summaries.into_iter().map(|s| (s.user_id, s)).collect();
    let mut payslips = Vec::with_capacity(roster.len());
    for member in roster {
        let summary = summary_map
            .get(&member.user_id)
            .cloned()
            .unwrap_or_else(|| blank_presence_summary(member.user_id));
        let user_assignments = by_user.get(&member.user_id).map_or(&[][..], Vec::as_slice);
        payslips.push(compose_payslip(member.user_id, user_assignments, &summary)?);
    }
    Ok(ComposedRunData {
        payslips,
        roster_names,
    })
}

fn actor_dto(id: Uuid, profiles: &HashMap<Uuid, ProfileSummary>) -> PayrollActorDto {
    PayrollActorDto {
        id,
        display_name: profiles.get(&id).map(|p| p.name.clone()),
    }
}

fn to_dto(record: RunWithTotalsRecord, profiles: &HashMap<Uuid, ProfileSummary>) -> PayrollRunDto {
    PayrollRunDto {
        id: record.id,
        year: record.year,
        month: record.month,
        kind: record.kind,
        sequence: record.sequence,
        status: record.status,
        rounding_rule: record.rounding_rule,
        note: record.note,
        submitted_at: record.submitted_at,
        approved_at: record.approved_at,
        created_at: record.created_at,
        totals: record.totals,
        created_by: actor_dto(record.created_by, profiles),
        submitted_by: record.submitted_by.map(|id| actor_dto(id, profiles)),
        approved_by: record.approved_by.map(|id| actor_dto(id, profiles)),
    }
}

pub(super) async fn enrich_runs(
    state: &HrState,
    records: Vec<RunWithTotalsRecord>,
) -> Result<Vec<PayrollRunDto>, AppError> {
    let mut actor_ids = Vec::with_capacity(records.len() * 3);
    for rec in &records {
        actor_ids.push(rec.created_by);
        if let Some(id) = rec.submitted_by {
            actor_ids.push(id);
        }
        if let Some(id) = rec.approved_by {
            actor_ids.push(id);
        }
    }
    let profiles = state.profile_lookup.find_by_user_ids(&actor_ids).await?;
    Ok(records
        .into_iter()
        .map(|rec| to_dto(rec, &profiles))
        .collect())
}

pub(super) async fn enrich_one_run(
    state: &HrState,
    record: RunWithTotalsRecord,
) -> Result<PayrollRunDto, AppError> {
    let mut actor_ids = vec![record.created_by];
    if let Some(id) = record.submitted_by {
        actor_ids.push(id);
    }
    if let Some(id) = record.approved_by {
        actor_ids.push(id);
    }
    let profiles = state.profile_lookup.find_by_user_ids(&actor_ids).await?;
    Ok(to_dto(record, &profiles))
}
