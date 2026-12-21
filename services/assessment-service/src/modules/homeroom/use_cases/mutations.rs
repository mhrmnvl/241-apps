use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::homeroom::access::{assert_may_write_subject, resolve_subject_assignment};
use crate::modules::homeroom::domain::HOMEROOM_ENROLLMENT_LIMIT;
use crate::modules::homeroom::domain_final::validate_manual_scores;
use crate::modules::homeroom::dtos_final::{ManualScoreInput, ScoreSubmissionResultDto};
use crate::modules::homeroom::repo::{scores, scores_write};
use crate::shared::classroom_lock::{ensure_classroom_unlocked, ensure_enrollments_unlocked};
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::find_latest_submissions;
use crate::shared::submission_rows::{ScoreSubmissionRecord, SubmittedScoreRow, to_submitted_rows};
use crate::state::AssessmentState;

const MANUAL_REFUSED_MSG: &str =
    "Hanya guru pengampu mapel ini di kelas ini yang dapat mengisi nilai manual";
const SUBMIT_REFUSED_MSG: &str =
    "Hanya guru pengampu mapel ini di kelas ini yang dapat mengirim nilai";

fn merge_snapshot_rows(
    live_rows: &[ReportCardScoreRow],
    previous: Option<&ScoreSubmissionRecord>,
    active: &HashSet<Uuid>,
) -> Vec<SubmittedScoreRow> {
    let mut snapshot_rows = to_submitted_rows(live_rows);
    if let Some(prev) = previous {
        for row in &prev.rows {
            if !active.contains(&row.enrollment_id) {
                snapshot_rows.push(row.clone());
            }
        }
    }
    snapshot_rows
}

pub(crate) async fn save_manual_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Option<Uuid>,
    records: Vec<ManualScoreInput>,
) -> Result<(), AppError> {
    validate_manual_scores(&records)?;
    let scope = resolve_subject_assignment(state, classroom_id, subject_id, semester_id).await?;
    assert_may_write_subject(state, user, scope, MANUAL_REFUSED_MSG).await?;
    ensure_classroom_unlocked(state, classroom_id, scope.semester_id).await?;
    let mut seen = HashSet::with_capacity(records.len());
    let unique_ids: Vec<Uuid> = records
        .iter()
        .map(|r| r.enrollment_id)
        .filter(|id| seen.insert(*id))
        .collect();
    if !unique_ids.is_empty() {
        let enrollments = state.enrollments.list_by_ids(&unique_ids).await?;
        if enrollments.len() != unique_ids.len() {
            return Err(AppError::bad_request(
                "Some enrollments were not found or are not active",
            ));
        }
        if enrollments.iter().any(|e| e.classroom_id != classroom_id) {
            return Err(AppError::bad_request(
                "Some enrollments do not belong to the assessment item classroom",
            ));
        }
        if enrollments
            .iter()
            .any(|e| e.semester_id != scope.semester_id)
        {
            return Err(AppError::bad_request(
                "Some enrollments do not belong to the assessment item semester",
            ));
        }
    }
    let user_uuid = user.user_uuid()?;
    scores_write::upsert_manual_scores_tx(
        &state.pool,
        scope.teaching_assignment_id,
        &records,
        user_uuid,
    )
    .await
}

pub(crate) async fn submit_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ScoreSubmissionResultDto, AppError> {
    let scope = resolve_subject_assignment(state, classroom_id, subject_id, semester_id).await?;
    assert_may_write_subject(state, user, scope, SUBMIT_REFUSED_MSG).await?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(scope.semester_id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        )
        .await?;
    if enrollments.is_empty() {
        return Err(AppError::bad_request("Belum ada siswa aktif di kelas ini"));
    }
    let active: HashSet<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let enrollment_ids: Vec<Uuid> = enrollments.into_iter().map(|e| e.id).collect();
    ensure_enrollments_unlocked(state, &enrollment_ids).await?;
    let ta_ids = [scope.teaching_assignment_id];
    let (live_all, latest_map, db_weights) = tokio::try_join!(
        scores::find_live_scores_batch(&state.pool, state.academic.as_ref(), &enrollment_ids),
        find_latest_submissions(&state.pool, &ta_ids),
        scores_write::load_weights_for_assignment(&state.pool, scope.teaching_assignment_id),
    )?;
    let live_rows: Vec<_> = live_all
        .into_iter()
        .filter(|row| row.assessment_item.teaching_assignment.id == scope.teaching_assignment_id)
        .collect();
    let weights = live_rows.first().map_or(db_weights, |row| {
        row.assessment_item
            .teaching_assignment
            .assessment_weights
            .clone()
    });
    let snapshot_rows = merge_snapshot_rows(
        &live_rows,
        latest_map.get(&scope.teaching_assignment_id),
        &active,
    );
    let submitted_at = scores_write::create_submission(
        &state.pool,
        scope.teaching_assignment_id,
        user.user_uuid()?,
        &weights,
        &snapshot_rows,
    )
    .await?;
    Ok(ScoreSubmissionResultDto { submitted_at })
}
