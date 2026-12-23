use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_grading::domain::GradingSessionRow;
use crate::modules::exam_grading::repo::sessions::publication_statuses;
use crate::modules::exam_sessions::{ExamSession, ExamSessionStatus};
use crate::state::ExamState;

use super::{best_effort_participant_numbers, student_refs_by_ids};

pub(crate) struct RowEntry {
    pub(crate) student_id: Uuid,
    pub(crate) session: Option<ExamSession>,
    pub(crate) makeup: bool,
}

pub(crate) async fn hydrate_session_rows(
    state: &ExamState,
    entries: Vec<RowEntry>,
    semester_id: Uuid,
) -> Result<Vec<GradingSessionRow>, AppError> {
    let student_ids: Vec<Uuid> = entries.iter().map(|e| e.student_id).collect();
    let session_ids: Vec<Uuid> = entries
        .iter()
        .filter_map(|e| e.session.as_ref().map(|s| s.id))
        .collect();
    let (refs, pubs, numbers) = tokio::join!(
        student_refs_by_ids(state, &student_ids),
        publication_statuses(&state.pool, &session_ids),
        best_effort_participant_numbers(state, &student_ids, semester_id),
    );
    let refs = refs?;
    let pubs = pubs?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            let label = refs.get(&entry.student_id);
            let s = entry.session.as_ref();
            let status = s.map(|row| row.status);
            GradingSessionRow {
                session_id: s.map(|row| row.id),
                student_id: entry.student_id,
                student_name: label.and_then(|l| l.name.clone()),
                student_nis: label.and_then(|l| l.nis.clone()),
                participant_number: numbers.get(&entry.student_id).cloned(),
                status,
                submitted_at: s.and_then(|row| row.submitted_at),
                raw_score: s.and_then(|row| row.raw_score),
                max_score: s.and_then(|row| row.max_score),
                awaiting_grading: matches!(
                    status,
                    Some(ExamSessionStatus::Submitted | ExamSessionStatus::Expired)
                ),
                violation_count: s.map_or(0, |row| row.violation_count),
                publication: s.and_then(|row| pubs.get(&row.id).copied()),
                makeup: entry.makeup,
            }
        })
        .collect())
}
