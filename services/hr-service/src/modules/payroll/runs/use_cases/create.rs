use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::{compose_for_roster, enrich_one_run, load_active_roster};
use crate::modules::payroll::audit::{ACTION_RUN_CREATE, record_payroll_audit};
use crate::modules::payroll::domain::PayrollRunKind;
use crate::modules::payroll::error::PayrollHttpError;
use crate::modules::payroll::runs::http::dto::{CreatePayrollRunInput, PayrollRunDto};
use crate::modules::payroll::runs::repo::{self, CreateRunParams};
use crate::state::HrState;

const MAX_NOTE_LEN: usize = 500;

fn validate_create_input(input: &CreatePayrollRunInput) -> Result<(), AppError> {
    if !(2000..=2100).contains(&input.year) {
        return Err(AppError::bad_request_code(
            "INVALID_YEAR",
            "year must be between 2000 and 2100",
        ));
    }
    if !(1..=12).contains(&input.month) {
        return Err(AppError::bad_request_code(
            "INVALID_MONTH",
            "month must be between 1 and 12",
        ));
    }
    if let Some(note) = &input.note
        && note.chars().count() > MAX_NOTE_LEN
    {
        return Err(AppError::bad_request_code(
            "NOTE_TOO_LONG",
            "note must be at most 500 characters",
        ));
    }
    Ok(())
}

async fn check_period_and_kind(
    state: &HrState,
    year: i32,
    month: i32,
    kind: PayrollRunKind,
) -> Result<(), AppError> {
    if !state.presence_lookup.is_period_closed(year, month).await? {
        return Err(AppError::conflict(
            "PERIOD_NOT_CLOSED",
            "The attendance period has not been closed",
        ));
    }
    let has_original = repo::has_active_original(&state.pool, year, month).await?;
    repo::check_kind_availability(kind, has_original)
}

pub(crate) async fn execute(
    state: &HrState,
    input: CreatePayrollRunInput,
    created_by: Uuid,
) -> Result<PayrollRunDto, PayrollHttpError> {
    validate_create_input(&input)?;
    let kind = input.kind.unwrap_or(PayrollRunKind::Original);
    check_period_and_kind(state, input.year, input.month, kind).await?;

    let roster = load_active_roster(state).await?;
    if roster.is_empty() {
        return Err(PayrollHttpError::unprocessable(
            "EMPTY_ROSTER",
            "No active employees for this period",
        ));
    }

    let composed = compose_for_roster(state, &roster, input.year, input.month).await?;
    let record = repo::create_run_with_payslips(
        &state.pool,
        CreateRunParams {
            year: input.year,
            month: input.month,
            kind,
            note: input.note,
            created_by,
        },
        &composed.payslips,
    )
    .await?;

    let dto = enrich_one_run(state, record).await?;
    let actor_str = created_by.to_string();
    let run_id_str = dto.id.to_string();
    record_payroll_audit(
        state.audit_log.as_ref(),
        ACTION_RUN_CREATE,
        Some(&actor_str),
        Some(&run_id_str),
        json!({
            "year": dto.year,
            "month": dto.month,
            "kind": dto.kind,
            "net": dto.totals.net,
        }),
    )
    .await;
    Ok(dto)
}
