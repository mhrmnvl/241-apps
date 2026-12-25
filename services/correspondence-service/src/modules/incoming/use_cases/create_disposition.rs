use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    CreateDispositionInput, DispositionDto, resolve_assignee_snapshot,
    validate_create_disposition_instruction,
};
use crate::modules::incoming::repo::{self, NewDispositionRecord};
use crate::modules::incoming::use_cases::write_disposition_audit;
use crate::platform::employee_lookup::EmployeeDirectoryRow;
use crate::state::CorrespondenceState;

fn find_employee_position(employees: &[EmployeeDirectoryRow], user_id: Uuid) -> Option<String> {
    employees
        .iter()
        .find(|emp| emp.user_id == user_id)
        .and_then(|emp| {
            let joined = emp
                .positions
                .iter()
                .map(|pos| pos.trim())
                .filter(|pos| !pos.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            (!joined.is_empty()).then_some(joined)
        })
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    incoming_letter_id: Uuid,
    input: CreateDispositionInput,
) -> Result<DispositionDto, AppError> {
    let actor_id = user.user_uuid()?;
    let instruction = validate_create_disposition_instruction(&input.instruction)?;
    if !repo::exists_active(&state.pool, incoming_letter_id).await? {
        return Err(AppError::not_found("INCOMING_LETTER_NOT_FOUND"));
    }
    let assignee_ids = [input.assignee_user_id];
    let (profiles_outcome, employees_outcome) = tokio::join!(
        state.identity_lookup.resolve_profiles(&assignee_ids),
        state.employee_lookup.list_employees()
    );
    let upstream_name = profiles_outcome
        .data
        .get(&input.assignee_user_id)
        .map(|profile| profile.name.as_str());
    let upstream_position = find_employee_position(&employees_outcome.data, input.assignee_user_id);
    let (name_snapshot, position_snapshot) = resolve_assignee_snapshot(
        upstream_name,
        input.assignee_name.as_deref(),
        upstream_position.as_deref(),
        input.assignee_position.as_deref(),
    )?;
    let record = NewDispositionRecord {
        incoming_letter_id,
        assignee_user_id: input.assignee_user_id,
        assignee_name_snapshot: name_snapshot,
        assignee_position_snapshot: position_snapshot,
        instruction,
        due_date: input.due_date,
        assigned_by_id: actor_id,
    };
    let mut tx = state.pool.begin().await?;
    if !repo::lock_by_id_for_share(&mut tx, incoming_letter_id).await? {
        return Err(AppError::not_found("INCOMING_LETTER_NOT_FOUND"));
    }
    let created = repo::insert_disposition_in_tx(&mut tx, &record).await?;
    tx.commit().await?;
    write_disposition_audit(
        state,
        &user.user_id,
        "correspondence-dispositions.create",
        created.id,
        json!({
            "incomingLetterId": created.incoming_letter_id,
            "assigneeUserId": created.assignee_user_id,
        }),
    )
    .await;
    Ok(created)
}
