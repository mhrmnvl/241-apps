use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::http::dto::{DailyPresenceDetailDto, PresenceActorDto, PresenceCorrectionDto};
use super::super::repo;
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    id: Uuid,
) -> Result<DailyPresenceDetailDto, AppError> {
    let row = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Catatan presensi harian tidak ditemukan"))?;
    let corrections = repo::corrections::list_for_daily_presence(&state.pool, id).await?;
    let actor_ids: Vec<Uuid> = corrections.iter().map(|c| c.actor_id).collect();
    let profiles = if actor_ids.is_empty() {
        HashMap::new()
    } else {
        state.profile_lookup.resolve_profiles(&actor_ids).await?
    };
    let correction_dtos = corrections
        .into_iter()
        .map(|c| {
            let actor = PresenceActorDto::from_profile(c.actor_id, profiles.get(&c.actor_id));
            PresenceCorrectionDto::from_row(c, actor)
        })
        .collect();

    Ok(DailyPresenceDetailDto {
        id: row.id,
        user_id: row.user_id,
        subject_type: row.subject_type,
        date: row.date,
        check_in_at: row.check_in_at,
        check_out_at: row.check_out_at,
        check_in_source: row.check_in_source,
        check_out_source: row.check_out_source,
        status: row.status,
        status_source: row.status_source,
        late_minutes: row.late_minutes,
        early_leave_minutes: row.early_leave_minutes,
        work_pattern_id: row.work_pattern_id,
        leave_request_id: row.leave_request_id,
        note: row.note,
        created_at: row.created_at,
        updated_at: row.updated_at,
        corrections: correction_dtos,
    })
}
