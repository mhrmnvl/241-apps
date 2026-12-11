use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{OfflinePublicationCounts, OfflineStudentState};
use crate::modules::exam_offline::repo::publications::queue_publication;
use crate::state::ExamState;

use super::roster::{OfflineAccess, load_offline_roster};

pub(crate) async fn request_offline_publication(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    confirm_missing: bool,
) -> Result<OfflinePublicationCounts, ExamError> {
    let roster = load_offline_roster(state, user, schedule_id, OfflineAccess::Write).await?;
    let missing: Vec<_> = roster
        .rows
        .iter()
        .filter(|r| r.state == OfflineStudentState::Missing)
        .collect();
    if !missing.is_empty() && !confirm_missing {
        let names: Vec<&str> = missing
            .iter()
            .map(|r| {
                r.name
                    .as_deref()
                    .or(r.participant_number.as_deref())
                    .unwrap_or("tanpa nama")
            })
            .collect();
        return Err(ExamError::conflict(
            "OFFLINE_SCORES_MISSING",
            format!(
                "Nilai {} siswa belum diisi: {}. Konfirmasi untuk tetap mengirim tanpa mereka.",
                missing.len(),
                names.join(", ")
            ),
        ));
    }
    let scored_ids: Vec<Uuid> = roster
        .rows
        .iter()
        .filter(|r| r.state == OfflineStudentState::Scored)
        .map(|r| r.student_id)
        .collect();
    let absent = roster
        .rows
        .iter()
        .filter(|r| r.state == OfflineStudentState::Absent)
        .count();
    let queued = queue_publication(&state.pool, roster.schedule.id, &scored_ids).await?;
    Ok(OfflinePublicationCounts {
        queued,
        missing: missing.len(),
        absent,
    })
}
