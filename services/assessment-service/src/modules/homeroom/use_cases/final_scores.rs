use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::final_scores_build::{ScoreAccumulators, process_enrollment_scores};
use super::final_scores_finalize::finalize_subjects;
use super::final_scores_scope::{
    EditableScope, FinalScoresScope, resolve_scope, seed_taught_subjects,
};
use crate::modules::homeroom::access::resolve_print_header;
use crate::modules::homeroom::domain::HOMEROOM_ENROLLMENT_LIMIT;
use crate::modules::homeroom::dtos_final::{ClassFinalScoresDto, SubjectFinalScorePrintDto};
use crate::modules::homeroom::repo::{scores, scores_submitted};
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::{find_latest_submissions, resolve_passing_scores_for_rows};
use crate::shared::signers::resolve_homeroom_semester;
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::state::AssessmentState;

type ScopedRows = (
    HashMap<Uuid, Vec<ReportCardScoreRow>>,
    HashMap<Uuid, Vec<ReportCardScoreRow>>,
    Vec<ReportCardScoreRow>,
);

async fn load_scoped_scores(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
    scope: &FinalScoresScope,
) -> Result<ScopedRows, AppError> {
    let live_all =
        scores::find_live_scores_batch(&state.pool, state.academic.as_ref(), enrollment_ids)
            .await?;
    let submitted_all = if matches!(scope.editable, EditableScope::All) {
        HashMap::new()
    } else {
        scores_submitted::find_submitted_scores_batch(
            &state.pool,
            state.academic.as_ref(),
            enrollment_ids,
        )
        .await?
    };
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

async fn load_sender_names(
    state: &AssessmentState,
    latest: &HashMap<Uuid, ScoreSubmissionRecord>,
) -> Result<HashMap<Uuid, String>, AppError> {
    let mut seen = HashSet::new();
    let sender_ids: Vec<Uuid> = latest
        .values()
        .filter_map(|s| s.submitted_by_id)
        .filter(|id| seen.insert(*id))
        .collect();
    if sender_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let profiles = state.profiles.find_by_user_ids(&sender_ids).await?;
    Ok(profiles.into_iter().map(|(uid, p)| (uid, p.name)).collect())
}

fn unique_assignment_ids(acc: &ScoreAccumulators) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    acc.assignment_by_subject
        .values()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect()
}

fn populate_accumulators(
    enrollments: &[crate::platform::enrollment_lookup::EnrollmentSummary],
    live_by_enr: &HashMap<Uuid, Vec<ReportCardScoreRow>>,
    sub_by_enr: &HashMap<Uuid, Vec<ReportCardScoreRow>>,
    editable: &EditableScope,
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
    acc: &mut ScoreAccumulators,
) {
    for enrollment in enrollments {
        let enr_live = live_by_enr
            .get(&enrollment.id)
            .map_or(&[][..], Vec::as_slice);
        let enr_sub = sub_by_enr
            .get(&enrollment.id)
            .map_or(&[][..], Vec::as_slice);
        process_enrollment_scores(
            enrollment,
            enr_live,
            enr_sub,
            editable,
            passing_map,
            default_passing_score,
            acc,
        );
    }
}

pub(crate) async fn get_class_final_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ClassFinalScoresDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let scope = resolve_scope(state, user, classroom_id, semester.id).await?;
    let (header, enrollments) = tokio::try_join!(
        resolve_print_header(state, classroom_id, semester.id),
        state.enrollments.list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        ),
    )?;
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let ((subjects, assignment_by_subject), (live_by_enr, sub_by_enr, all_scoped)) = tokio::try_join!(
        seed_taught_subjects(state, scope.taught.as_ref(), header.default_passing_score),
        load_scoped_scores(state, &enrollment_ids, &scope),
    )?;
    let passing_map = resolve_passing_scores_for_rows(state.academic.as_ref(), &all_scoped).await?;
    let mut acc = ScoreAccumulators {
        subjects,
        rows_by_subject: HashMap::new(),
        assignment_by_subject,
        live_by_assignment: HashMap::new(),
    };
    populate_accumulators(
        &enrollments,
        &live_by_enr,
        &sub_by_enr,
        &scope.editable,
        &passing_map,
        header.default_passing_score,
        &mut acc,
    );
    let ta_ids = unique_assignment_ids(&acc);
    let latest = find_latest_submissions(&state.pool, &ta_ids).await?;
    let sender_names = load_sender_names(state, &latest).await?;
    let final_subjects =
        finalize_subjects(acc, &enrollments, &scope.editable, &latest, &sender_names);
    Ok(ClassFinalScoresDto {
        classroom_id,
        semester_id: semester.id,
        class_name: header.class_name,
        semester_name: header.semester_name,
        academic_year_name: header.academic_year_name,
        school: header.school,
        subjects: final_subjects,
    })
}

pub(crate) async fn get_subject_final_score(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<SubjectFinalScorePrintDto, AppError> {
    let class_scores = get_class_final_scores(state, user, classroom_id, semester_id).await?;
    let subject = class_scores
        .subjects
        .into_iter()
        .find(|s| s.subject_id == subject_id)
        .ok_or_else(|| AppError::not_found("Mata pelajaran tidak ditemukan"))?;
    Ok(SubjectFinalScorePrintDto {
        classroom_id: class_scores.classroom_id,
        semester_id: class_scores.semester_id,
        class_name: class_scores.class_name,
        semester_name: class_scores.semester_name,
        academic_year_name: class_scores.academic_year_name,
        school: class_scores.school,
        subject,
    })
}
