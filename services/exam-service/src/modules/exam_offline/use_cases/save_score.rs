use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_offline::domain::{
    OFFLINE_NOTE_MAX, OfflineRosterRow, OfflineStudentStatus, offline_score_problem,
    offline_status_of,
};
use crate::modules::exam_offline::dtos::{NotePatch, SaveOfflineScoreRequest};
use crate::modules::exam_offline::repo::results::{OfflineScoreWrite, save_offline_result_atomic};
use crate::state::ExamState;

use super::roster::{OfflineAccess, load_offline_roster};

fn resolve_note_patch(patch: NotePatch) -> Result<Option<String>, AppError> {
    match patch {
        NotePatch::Keep => Ok(None),
        NotePatch::Set(val) => {
            let trimmed = val.as_deref().unwrap_or("").trim().to_owned();
            if trimmed.chars().count() > OFFLINE_NOTE_MAX {
                return Err(AppError::bad_request("FIELD_TOO_LONG")
                    .with("field", "notes")
                    .with("max", 300));
            }
            Ok(Some(trimmed))
        }
    }
}

pub(crate) async fn save_offline_score(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    student_id: Uuid,
    req: SaveOfflineScoreRequest,
    now: Timestamp,
) -> Result<OfflineRosterRow, AppError> {
    let actor_id = user.user_uuid()?;
    let roster = load_offline_roster(state, user, schedule_id, OfflineAccess::Write).await?;
    let Some(row) = roster.rows.into_iter().find(|r| r.student_id == student_id) else {
        return Err(AppError::not_found("STUDENT_NOT_IN_EXAM_CLASSROOM"));
    };
    if row.status == OfflineStudentStatus::Absent {
        return Err(AppError::conflict("STUDENT_ABSENT"));
    }
    if let Some(score) = req.raw_score
        && let Some(problem) = offline_score_problem(score, roster.activity.max_score)
    {
        return Err(AppError::BadRequest(problem));
    }
    let note = resolve_note_patch(req.note)?;
    let saved = save_offline_result_atomic(
        &state.pool,
        &OfflineScoreWrite {
            schedule_id: roster.schedule.id,
            student_id: row.student_id,
            raw_score: req.raw_score,
            note,
            entered_by_id: actor_id,
            entered_at: crate::shared::trunc_micros(now),
        },
    )
    .await?;
    Ok(OfflineRosterRow {
        student_id: row.student_id,
        participant_number: row.participant_number,
        name: row.name,
        status: offline_status_of(false, saved.raw_score),
        raw_score: saved.raw_score,
        note: (!saved.note.is_empty()).then_some(saved.note),
        publication: saved.publication_status,
    })
}
