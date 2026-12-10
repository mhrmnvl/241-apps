use platform_core::error::AppError;
use uuid::Uuid;

use super::super::http::dto::{
    CreateWorkPatternAssignmentInput, WorkPatternAssignmentDto, WorkPatternAssignmentHolderDto,
};
use super::super::repo;
use crate::shared::date::parse_flexible_date;
use crate::state::PresenceState;

pub(crate) async fn list(
    state: &PresenceState,
    user_id: Option<Uuid>,
) -> Result<Vec<WorkPatternAssignmentDto>, AppError> {
    let rows = repo::assignments::list_assignments(&state.pool, user_id).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids: Vec<Uuid> = rows.iter().map(|row| row.user_id).collect();
    let profiles = state.profile_lookup.resolve_profiles(&user_ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let holder = WorkPatternAssignmentHolderDto::from_profile(
                row.user_id,
                profiles.get(&row.user_id),
            );
            row.into_dto(holder)
        })
        .collect())
}

pub(crate) async fn assign(
    state: &PresenceState,
    input: CreateWorkPatternAssignmentInput,
) -> Result<WorkPatternAssignmentDto, AppError> {
    let effective_from = parse_flexible_date(&input.effective_from)?;
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[input.user_id])
        .await?;
    let holder =
        WorkPatternAssignmentHolderDto::from_profile(input.user_id, profiles.get(&input.user_id));
    let row = repo::assignments::assign_pattern(
        &state.pool,
        input.user_id,
        input.work_pattern_id,
        effective_from,
    )
    .await?;
    Ok(row.into_dto(holder))
}
