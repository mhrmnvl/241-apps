use std::collections::HashMap;

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{compose_for_roster, enrich_one_run, load_active_roster};
use crate::modules::payroll::audit::{ACTION_RUN_RECALCULATE, record_payroll_audit};
use crate::modules::payroll::domain::{
    PayslipNetSnapshot, assert_recalculate_allowed, compare_previous_draft,
};
use crate::modules::payroll::error::PayrollHttpError;
use crate::modules::payroll::runs::http::dto::RecalculatedPayrollRunDto;
use crate::modules::payroll::runs::repo;
use crate::state::HrState;

async fn build_before_snapshots(
    state: &HrState,
    before_nets: Vec<(Uuid, i64)>,
    roster_names: &HashMap<Uuid, String>,
) -> Result<Vec<PayslipNetSnapshot>, AppError> {
    let missing_ids: Vec<Uuid> = before_nets
        .iter()
        .map(|(uid, _)| *uid)
        .filter(|uid| !roster_names.contains_key(uid))
        .collect();
    let extra_profiles = if missing_ids.is_empty() {
        HashMap::new()
    } else {
        state.profile_lookup.find_by_user_ids(&missing_ids).await?
    };
    Ok(before_nets
        .into_iter()
        .map(|(user_id, net)| {
            let display_name = roster_names
                .get(&user_id)
                .cloned()
                .or_else(|| extra_profiles.get(&user_id).map(|p| p.name.clone()));
            PayslipNetSnapshot {
                user_id,
                display_name,
                net,
            }
        })
        .collect())
}

pub(crate) async fn execute(
    state: &HrState,
    run_id: Uuid,
    actor_id: Uuid,
) -> Result<RecalculatedPayrollRunDto, PayrollHttpError> {
    let header = repo::find_run_header(&state.pool, run_id)
        .await?
        .ok_or_else(|| AppError::not_found("Penggajian tidak ditemukan"))?;
    assert_recalculate_allowed(header.status)?;

    let roster = load_active_roster(state).await?;
    if roster.is_empty() {
        return Err(PayrollHttpError::unprocessable(
            "EMPTY_ROSTER",
            "Tidak ada pegawai aktif pada periode ini",
        ));
    }
    let composed = compose_for_roster(state, &roster, header.year, header.month).await?;
    let (record, before_nets) =
        repo::replace_draft_payslips(&state.pool, run_id, &composed.payslips).await?;

    let raw_before: Vec<PayslipNetSnapshot> = before_nets
        .iter()
        .map(|&(user_id, net)| PayslipNetSnapshot {
            user_id,
            display_name: None,
            net,
        })
        .collect();
    let changed_count =
        compare_previous_draft(&raw_before, &composed.payslips, &composed.roster_names)
            .changed_payslips
            .len();
    let actor_str = actor_id.to_string();
    let run_id_str = run_id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_RUN_RECALCULATE,
        Some(&actor_str),
        Some(&run_id_str),
        json!({
            "changed": changed_count,
            "net": record.totals.net,
        }),
    )
    .await;

    let before_snapshots =
        build_before_snapshots(state, before_nets, &composed.roster_names).await?;
    let previous_draft = compare_previous_draft(
        &before_snapshots,
        &composed.payslips,
        &composed.roster_names,
    );
    let run_dto = enrich_one_run(state, record).await?;
    Ok(RecalculatedPayrollRunDto::from_run(run_dto, previous_draft))
}
