use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use uuid::Uuid;

use crate::modules::cases::domain::UpdateCaseInput;
use crate::modules::cases::repo;
use crate::modules::cases::use_cases::dto::{CaseDetailDto, map_case_detail};
use crate::modules::cases::use_cases::{
    build_case_audit_meta, resolve_user_names_best_effort, write_case_audit,
};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
    input: UpdateCaseInput,
) -> Result<CaseDetailDto, AppError> {
    let validated = input.validate()?;
    let today = today_jakarta(&state.tz);
    let updated =
        repo::commands::update_case(&state.pool, id, actor_uuid, &validated, today).await?;
    write_case_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.case.updated",
        "counseling_case",
        updated.id,
        Some(build_case_audit_meta(&updated)),
    )
    .await;
    let ids: Vec<Uuid> = updated.assigned_counselor_user_id.into_iter().collect();
    let names = resolve_user_names_best_effort(state, &ids).await;
    let linked = repo::queries::list_linked_incidents(&state.pool, id).await?;
    Ok(map_case_detail(updated, linked, &names))
}
