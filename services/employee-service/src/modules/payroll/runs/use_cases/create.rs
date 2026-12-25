use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{compose_for_roster, enrich_one_run, load_active_roster};
use crate::modules::payroll::audit::{ACTION_RUN_CREATE, record_payroll_audit};
use crate::modules::payroll::domain::PayrollRunKind;
use crate::modules::payroll::runs::http::dto::{CreatePayrollRunInput, PayrollRunDto};
use crate::modules::payroll::runs::repo::{self, CreateRunParams};
use crate::state::EmployeeState;

const MAX_NOTE_LEN: usize = 500;

fn validate_create_input(input: &CreatePayrollRunInput) -> Result<(), AppError> {
    if !(2000..=2100).contains(&input.year) {
        return Err(AppError::bad_request("YEAR_OUT_OF_RANGE")
            .with("min", 2000)
            .with("max", 2100));
    }
    if !(1..=12).contains(&input.month) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "month")
            .with("min", 1)
            .with("max", 12));
    }
    if let Some(note) = &input.note
        && note.chars().count() > MAX_NOTE_LEN
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "notes")
            .with("max", 500));
    }
    Ok(())
}

async fn check_period_and_kind(
    state: &EmployeeState,
    year: i32,
    month: i32,
    kind: PayrollRunKind,
) -> Result<(), AppError> {
    if !state.presence_lookup.is_period_closed(year, month).await? {
        return Err(AppError::conflict("PERIOD_NOT_CLOSED"));
    }
    let has_original = repo::has_active_original(&state.pool, year, month).await?;
    repo::check_kind_availability(kind, has_original)
}

pub(crate) async fn execute(
    state: &EmployeeState,
    input: CreatePayrollRunInput,
    created_by_id: Uuid,
) -> Result<PayrollRunDto, AppError> {
    validate_create_input(&input)?;
    let kind = input.kind.unwrap_or(PayrollRunKind::Original);
    check_period_and_kind(state, input.year, input.month, kind).await?;

    let roster = load_active_roster(state).await?;
    if roster.is_empty() {
        return Err(AppError::unprocessable("EMPTY_ROSTER"));
    }

    let composed = compose_for_roster(state, &roster, input.year, input.month).await?;
    let record = repo::create_run_with_payslips(
        &state.pool,
        CreateRunParams {
            year: input.year,
            month: input.month,
            kind,
            note: input.note,
            created_by_id,
        },
        &composed.payslips,
    )
    .await?;

    let actor_str = created_by_id.to_string();
    let run_id_str = record.id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_RUN_CREATE,
        Some(&actor_str),
        Some(&run_id_str),
        json!({
            "year": record.year,
            "month": record.month,
            "kind": record.kind,
            "net": record.totals.net,
        }),
    )
    .await;
    enrich_one_run(state, record).await
}
