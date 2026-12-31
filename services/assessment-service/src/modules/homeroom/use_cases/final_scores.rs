use std::collections::{HashMap, HashSet};

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::final_scores_build::{ScoreAccumulators, process_enrollment_scores};
use super::final_scores_finalize::finalize_subjects;
use super::final_scores_load::{
    ScopedRows, load_scoped_scores, load_user_names, resolve_subject_assignments,
};
use super::final_scores_scope::{
    EditableScope, FinalScoresScope, resolve_scope, seed_taught_subjects,
};
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::modules::homeroom::access::resolve_print_header;
use crate::modules::homeroom::domain::HOMEROOM_ENROLLMENT_LIMIT;
use crate::modules::homeroom::dtos_final::{
    ClassFinalScoresDto, FinalScoreSubjectDto, SubjectFinalScorePrintDto,
};
use crate::shared::classroom_lock::is_classroom_locked;
use crate::shared::grading_query::{find_latest_submissions, resolve_passing_scores_for_rows};
use crate::shared::signers::resolve_homeroom_semester;
use crate::shared::subject_places::{load_subject_places, sorted_places};
use crate::state::AssessmentState;

fn unique_assignment_ids(acc: &ScoreAccumulators) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    acc.assignment_by_subject
        .values()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect()
}

fn populate_accumulators(
    enrollments: &[EnrollmentSummary],
    scoped_rows: &ScopedRows,
    editable: &EditableScope,
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
    acc: &mut ScoreAccumulators,
) {
    let (live_by_enr, sub_by_enr, _) = scoped_rows;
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

fn teacher_user_map(
    assignments: &HashMap<Uuid, crate::clients::academic_lookup::TeachingAssignmentDetail>,
) -> HashMap<Uuid, Uuid> {
    assignments
        .iter()
        .filter_map(|(&sid, ta)| ta.employee_user_id.map(|uid| (sid, uid)))
        .collect()
}

async fn build_final_subjects(
    state: &AssessmentState,
    enrollments: &[EnrollmentSummary],
    scope: &FinalScoresScope,
    teacher_user_by_subject: &HashMap<Uuid, Uuid>,
    default_passing_score: i32,
    scoped_rows: ScopedRows,
    seeded: (
        HashMap<Uuid, crate::modules::homeroom::dtos_final::FinalScoreSubjectDto>,
        HashMap<Uuid, Uuid>,
    ),
) -> Result<Vec<FinalScoreSubjectDto>, AppError> {
    let mut acc = ScoreAccumulators {
        subjects: seeded.0,
        rows_by_subject: HashMap::new(),
        assignment_by_subject: seeded.1,
        live_by_assignment: HashMap::new(),
    };
    let passing_map =
        resolve_passing_scores_for_rows(state.academic.as_ref(), &scoped_rows.2).await?;
    populate_accumulators(
        enrollments,
        &scoped_rows,
        &scope.editable,
        &passing_map,
        default_passing_score,
        &mut acc,
    );
    let ta_ids = unique_assignment_ids(&acc);
    let latest = find_latest_submissions(&state.pool, &ta_ids).await?;
    let user_names = load_user_names(state, &latest, teacher_user_by_subject).await?;
    Ok(finalize_subjects(
        acc,
        enrollments,
        &scope.editable,
        &latest,
        teacher_user_by_subject,
        &user_names,
    ))
}

pub(crate) async fn get_class_final_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ClassFinalScoresDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let scope = resolve_scope(state, user, classroom_id, semester.id).await?;
    let (header, enrollments, class_assignments) = tokio::try_join!(
        resolve_print_header(state, classroom_id, semester.id),
        state.enrollments.list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        ),
        resolve_subject_assignments(state, &scope, classroom_id, semester.id),
    )?;
    let teacher_user_by_subject = teacher_user_map(&class_assignments);
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let (seeded, scoped_rows, is_locked) = tokio::try_join!(
        seed_taught_subjects(
            state,
            Some(&class_assignments),
            header.default_passing_score
        ),
        load_scoped_scores(state, &enrollment_ids, &scope),
        is_classroom_locked(state, &enrollment_ids),
    )?;
    let final_subjects = build_final_subjects(
        state,
        &enrollments,
        &scope,
        &teacher_user_by_subject,
        header.default_passing_score,
        scoped_rows,
        seeded,
    )
    .await?;
    let subject_ids = final_subjects.iter().map(|s| s.subject_id).collect();
    let places = load_subject_places(state.academic.as_ref(), subject_ids).await?;
    Ok(ClassFinalScoresDto {
        classroom_id,
        semester_id: semester.id,
        class_name: header.class_name,
        semester_name: header.semester_name,
        academic_year_name: header.academic_year_name,
        is_locked,
        school: header.school,
        subjects: final_subjects,
        subject_placements: sorted_places(places.into_values()),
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
        .ok_or_else(|| AppError::not_found("SUBJECT_NOT_FOUND"))?;
    Ok(SubjectFinalScorePrintDto {
        classroom_id: class_scores.classroom_id,
        semester_id: class_scores.semester_id,
        class_name: class_scores.class_name,
        semester_name: class_scores.semester_name,
        academic_year_name: class_scores.academic_year_name,
        is_locked: class_scores.is_locked,
        school: class_scores.school,
        subject,
    })
}
