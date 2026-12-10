use std::collections::{BTreeMap, HashMap};

use uuid::Uuid;

use super::final_scores_scope::EditableScope;
use crate::modules::homeroom::domain_final::calculated_of;
use crate::modules::homeroom::dtos_final::{
    FinalScoreItemDto, FinalScoreStudentDto, FinalScoreSubjectDto,
};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::grading::{
    ReportCardScoreRow, ReportCardTeachingAssignment, SubjectGradeInput, calculate_subject_grades,
    group_scores_by_subject, missing_types, scores_by_type,
};
use crate::shared::types::AssessmentType;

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
        submission: None,
        has_unsent_changes: false,
        students: Vec::new(),
    }
}

fn build_student_row(
    enrollment: &EnrollmentSummary,
    input: &SubjectGradeInput,
    scores: &[ReportCardScoreRow],
) -> FinalScoreStudentDto {
    let types = scores_by_type(input);
    let grade = calculate_subject_grades(std::slice::from_ref(input))
        .into_iter()
        .next();
    let type_weights: BTreeMap<String, f64> = input
        .type_weights
        .iter()
        .map(|(k, v)| (k.as_str().to_owned(), *v))
        .collect();
    let items = scores
        .iter()
        .filter(|row| {
            row.score.is_some()
                && !row.assessment_item.is_final_override
                && row.assessment_item.teaching_assignment.subject.id == input.subject_id
        })
        .map(|row| FinalScoreItemDto {
            name: row.assessment_item.name.clone(),
            assessment_type: row.assessment_item.assessment_type,
            score: row.score.unwrap_or(0.0),
            max_score: row.assessment_item.max_score,
            weight: row.assessment_item.weight,
            adjusted: row.adjusted,
            original_score: row.original_score,
        })
        .collect();
    FinalScoreStudentDto {
        enrollment_id: enrollment.id,
        student_name: enrollment.student_name.clone(),
        student_nis: enrollment.student_nis.clone(),
        student_nisn: enrollment.student_nisn.clone(),
        daily: types.get(&AssessmentType::Daily).copied(),
        assignment: types.get(&AssessmentType::Assignment).copied(),
        practical: types.get(&AssessmentType::Practical).copied(),
        midterm: types.get(&AssessmentType::Midterm).copied(),
        final_score: types.get(&AssessmentType::Final).copied(),
        score: grade.as_ref().map(|g| g.score_value),
        predicate: grade.as_ref().map(|g| g.predicate),
        is_complete: grade.as_ref().map(|g| g.is_complete),
        manual_score: input.manual_score,
        calculated_score: calculated_of(input),
        type_weights,
        missing_types: missing_types(input),
        items,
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
