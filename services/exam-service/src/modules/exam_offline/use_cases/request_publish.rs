use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_offline::domain::{OfflinePublicationCounts, OfflineStudentStatus};
use crate::modules::exam_offline::repo::publications::queue_publication;
use crate::state::ExamState;

use super::roster::{OfflineAccess, load_offline_roster};

pub(crate) async fn request_offline_publication(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    confirm_missing: bool,
) -> Result<OfflinePublicationCounts, AppError> {
    let roster = load_offline_roster(state, user, schedule_id, OfflineAccess::Write).await?;
    let missing: Vec<_> = roster
        .rows
        .iter()
        .filter(|r| r.status == OfflineStudentStatus::Missing)
        .collect();
    if !missing.is_empty() && !confirm_missing {
        let names: Vec<&str> = missing
            .iter()
            .filter_map(|r| r.name.as_deref().or(r.participant_number.as_deref()))
            .collect();
        return Err(AppError::conflict("OFFLINE_SCORES_MISSING")
            .with("count", missing.len())
            .with("students", names));
    }
    let scored_ids: Vec<Uuid> = roster
        .rows
        .iter()
        .filter(|r| r.status == OfflineStudentStatus::Scored)
        .map(|r| r.student_id)
        .collect();
    let absent = roster
        .rows
        .iter()
        .filter(|r| r.status == OfflineStudentStatus::Absent)
        .count();
    let queued = queue_publication(&state.pool, roster.schedule.id, &scored_ids).await?;
    Ok(OfflinePublicationCounts {
        queued,
        missing: missing.len(),
        absent,
    })
}
