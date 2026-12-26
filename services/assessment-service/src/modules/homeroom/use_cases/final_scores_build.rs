use std::collections::HashMap;

use uuid::Uuid;

use super::final_scores_scope::EditableScope;
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::modules::homeroom::domain_final::calculated_of;
use crate::modules::homeroom::dtos_final::{
    FinalScoreItemDto, FinalScoreStudentDto, FinalScoreSubjectDto, FinalScoreWeightsDto,
};
use crate::shared::grading::{
    ReportCardScoreRow, ReportCardTeachingAssignment, ScoredAssessment, SubjectGradeInput,
    calculate_subject_grades, final_weights_of, group_scores_by_subject, rdm_parts,
    to_rdm_item_value,
};
use crate::shared::unsent_scores::SubmissionStatus;

pub(super) struct ScoreAccumulators {
    pub subjects: HashMap<Uuid, FinalScoreSubjectDto>,
    pub rows_by_subject: HashMap<Uuid, HashMap<Uuid, FinalScoreStudentDto>>,
    pub assignment_by_subject: HashMap<Uuid, Uuid>,
    pub live_by_assignment: HashMap<Uuid, Vec<ReportCardScoreRow>>,
}

pub(super) fn blank_subject_shell(
    subject_id: Uuid,
    name: String,
    code: Option<String>,
    passing_score: i32,
) -> FinalScoreSubjectDto {
    FinalScoreSubjectDto {
        subject_id,
        name,
        code,
        passing_score,
        can_edit_manual: false,
        teaching_assignment_id: None,
        teacher_name: None,
        submission: None,
        submission_status: SubmissionStatus::NotSubmitted,
        students: Vec::new(),
    }
}

fn build_item_dtos(
    input: &SubjectGradeInput,
    scores: &[ReportCardScoreRow],
) -> Vec<FinalScoreItemDto> {
    let scored_by_id: HashMap<Uuid, &ScoredAssessment> = input
        .assessments
        .iter()
        .map(|row| (row.item_id, row))
        .collect();
    let score_by_item: HashMap<Uuid, &ReportCardScoreRow> = scores
        .iter()
        .filter(|row| row.assessment_item.teaching_assignment.subject.id == input.subject_id)
        .map(|row| (row.assessment_item_id, row))
        .collect();
    input
        .assessed_items
        .iter()
        .map(|item| {
            let row = scored_by_id.get(&item.id).copied();
            let live = score_by_item.get(&item.id).copied();
            let score = row.map(|r| r.score);
            FinalScoreItemDto {
                name: item.name.clone(),
                assessment_type: item.assessment_type,
                score,
                max_score: item.max_score,
                value: to_rdm_item_value(score, item.max_score),
                adjusted: live.is_some_and(|l| l.adjusted),
                original_score: live.and_then(|l| l.original_score),
            }
        })
        .collect()
}

fn build_student_row(
    enrollment: &EnrollmentSummary,
    input: &SubjectGradeInput,
    scores: &[ReportCardScoreRow],
) -> FinalScoreStudentDto {
    let parts = rdm_parts(input);
    let weights = final_weights_of(&input.type_weights);
    let grade = calculate_subject_grades(std::slice::from_ref(input))
        .into_iter()
        .next();
    FinalScoreStudentDto {
        enrollment_id: enrollment.id,
        student_name: enrollment.student_name.clone(),
        student_nis: enrollment.student_nis.clone(),
        student_nisn: enrollment.student_nisn.clone(),
        student_gender: enrollment.student_gender.clone(),
        student_birth_place: enrollment.student_birth_place.clone(),
        student_birth_date: enrollment.student_birth_date.clone(),
        summative: parts.summative,
        sas: parts.sas,
        score: grade.as_ref().map(|g| g.score_value),
        predicate: grade.as_ref().map(|g| g.predicate),
        is_complete: grade.as_ref().map(|g| g.is_complete),
        competency: grade.as_ref().and_then(|g| g.competency.clone()),
        manual_score: input.manual_score,
        calculated_score: calculated_of(input),
        weights: FinalScoreWeightsDto {
            summative: weights.summative,
            sas: weights.sas,
        },
        items: build_item_dtos(input, scores),
    }
}

fn pass_of(
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
) -> impl Fn(&ReportCardTeachingAssignment, Uuid) -> i32 + '_ {
    move |assignment, subject_id| {
        assignment
            .passing_score
            .or_else(|| {
                passing_map
                    .get(&(
                        assignment.classroom.grade_id,
                        assignment.classroom.academic_year_id,
                        subject_id,
                    ))
                    .copied()
            })
            .unwrap_or(default_passing_score)
    }
}

fn index_assignment_rows(
    enr_live: &[ReportCardScoreRow],
    enr_submitted: &[ReportCardScoreRow],
    acc: &mut ScoreAccumulators,
) {
    for row in enr_live {
        let ta_id = row.assessment_item.teaching_assignment.id;
        let sub_id = row.assessment_item.teaching_assignment.subject.id;
        acc.assignment_by_subject.insert(sub_id, ta_id);
        acc.live_by_assignment
            .entry(ta_id)
            .or_default()
            .push(row.clone());
    }
    for row in enr_submitted {
        let ta_id = row.assessment_item.teaching_assignment.id;
        let sub_id = row.assessment_item.teaching_assignment.subject.id;
        acc.assignment_by_subject.entry(sub_id).or_insert(ta_id);
    }
}

pub(super) fn process_enrollment_scores(
    enrollment: &EnrollmentSummary,
    enr_live: &[ReportCardScoreRow],
    enr_submitted: &[ReportCardScoreRow],
    editable: &EditableScope,
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
    acc: &mut ScoreAccumulators,
) {
    let resolver = pass_of(passing_map, default_passing_score);
    index_assignment_rows(enr_live, enr_submitted, acc);
    for input in group_scores_by_subject(enr_live, &resolver) {
        acc.subjects.entry(input.subject_id).or_insert_with(|| {
            blank_subject_shell(
                input.subject_id,
                input.subject_name,
                input.subject_code,
                input.passing_score,
            )
        });
    }
    let mut visible: Vec<ReportCardScoreRow> = enr_live
        .iter()
        .filter(|r| editable.contains(r.assessment_item.teaching_assignment.subject.id))
        .cloned()
        .collect();
    visible.extend(enr_submitted.iter().cloned());
    for input in group_scores_by_subject(&visible, &resolver) {
        if let Some(known) = acc.subjects.get_mut(&input.subject_id) {
            known.passing_score = input.passing_score;
        } else {
            acc.subjects.insert(
                input.subject_id,
                blank_subject_shell(
                    input.subject_id,
                    input.subject_name.clone(),
                    input.subject_code.clone(),
                    input.passing_score,
                ),
            );
        }
        let student_row = build_student_row(enrollment, &input, &visible);
        acc.rows_by_subject
            .entry(input.subject_id)
            .or_default()
            .insert(enrollment.id, student_row);
    }
}
