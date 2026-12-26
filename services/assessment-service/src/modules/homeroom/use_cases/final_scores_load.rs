use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use uuid::Uuid;

use super::final_scores_scope::FinalScoresScope;
use crate::clients::academic_lookup::TeachingAssignmentDetail;
use crate::modules::homeroom::repo::scores;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::report_card_builder::find_submitted_scores_batch;
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::state::AssessmentState;

pub(super) type ScopedRows = (
    HashMap<Uuid, Vec<ReportCardScoreRow>>,
    HashMap<Uuid, Vec<ReportCardScoreRow>>,
    Vec<ReportCardScoreRow>,
);

pub(super) async fn load_scoped_scores(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
    scope: &FinalScoresScope,
) -> Result<ScopedRows, AppError> {
    let (live_all, submitted_all) = tokio::try_join!(
        scores::find_live_scores_batch(&state.pool, state.academic.as_ref(), enrollment_ids),
        find_submitted_scores_batch(&state.pool, state.academic.as_ref(), enrollment_ids),
    )?;
    let in_scope = |row: &ReportCardScoreRow| {
        scope
            .taught
            .as_ref()
            .is_none_or(|m| m.contains_key(&row.assessment_item.teaching_assignment.subject.id))
    };
    let mut live_by_enr: HashMap<Uuid, Vec<ReportCardScoreRow>> = HashMap::new();
    let mut all_scoped = Vec::new();
    for row in live_all.into_iter().filter(in_scope) {
        all_scoped.push(row.clone());
        live_by_enr.entry(row.enrollment_id).or_default().push(row);
    }
    let mut sub_by_enr: HashMap<Uuid, Vec<ReportCardScoreRow>> = HashMap::new();
    for (eid, rows) in submitted_all {
        let filtered: Vec<ReportCardScoreRow> = rows
            .into_iter()
            .filter(|r| {
                in_scope(r)
                    && !scope
                        .editable
                        .contains(r.assessment_item.teaching_assignment.subject.id)
            })
            .collect();
        all_scoped.extend(filtered.iter().cloned());
        sub_by_enr.insert(eid, filtered);
    }
    Ok((live_by_enr, sub_by_enr, all_scoped))
}

pub(super) async fn load_user_names(
    state: &AssessmentState,
    latest: &HashMap<Uuid, ScoreSubmissionRecord>,
    teacher_user_by_subject: &HashMap<Uuid, Uuid>,
) -> Result<HashMap<Uuid, String>, AppError> {
    let mut seen = HashSet::new();
    let user_ids: Vec<Uuid> = latest
        .values()
        .filter_map(|s| s.submitted_by_id)
        .chain(teacher_user_by_subject.values().copied())
        .filter(|id| seen.insert(*id))
        .collect();
    if user_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let profiles = state.profiles.find_by_user_ids(&user_ids).await?;
    Ok(profiles.into_iter().map(|(uid, p)| (uid, p.name)).collect())
}

pub(super) async fn resolve_subject_assignments(
    state: &AssessmentState,
    scope: &FinalScoresScope,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<HashMap<Uuid, TeachingAssignmentDetail>, AppError> {
    if let Some(taught) = &scope.taught {
        return Ok(taught.clone());
    }
    let list = state
        .academic
        .list_teaching_assignments_by_classroom(classroom_id, semester_id)
        .await?;
    Ok(list.into_iter().map(|a| (a.subject_id, a)).collect())
}
