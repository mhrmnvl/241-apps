use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::final_scores_build::ScoreAccumulators;
use super::final_scores_scope::EditableScope;
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::modules::homeroom::domain::cmp_name;
use crate::modules::homeroom::dtos_final::{
    FinalScoreStudentDto, FinalScoreSubjectDto, FinalScoreSubmissionDto, FinalScoreWeightsDto,
};
use crate::shared::grading::{DEFAULT_SAS_WEIGHT, DEFAULT_SUMMATIVE_WEIGHT};
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::shared::unsent_scores::{SubmissionStatus, has_unsent_scores};

fn empty_student_row(enrollment: &EnrollmentSummary) -> FinalScoreStudentDto {
    FinalScoreStudentDto {
        enrollment_id: enrollment.id,
        student_name: enrollment.student_name.clone(),
        student_nis: enrollment.student_nis.clone(),
        student_nisn: enrollment.student_nisn.clone(),
        student_gender: enrollment.student_gender.clone(),
        student_birth_place: enrollment.student_birth_place.clone(),
        student_birth_date: enrollment.student_birth_date.clone(),
        summative: None,
        sas: None,
        score: None,
        predicate: None,
        is_complete: None,
        competency: None,
        manual_score: None,
        calculated_score: None,
        weights: FinalScoreWeightsDto {
            summative: DEFAULT_SUMMATIVE_WEIGHT,
            sas: DEFAULT_SAS_WEIGHT,
        },
        items: Vec::new(),
    }
}

pub(super) fn finalize_subjects(
    acc: ScoreAccumulators,
    enrollments: &[EnrollmentSummary],
    editable: &EditableScope,
    latest: &HashMap<Uuid, ScoreSubmissionRecord>,
    teacher_user_by_subject: &HashMap<Uuid, Uuid>,
    user_names: &HashMap<Uuid, String>,
) -> Vec<FinalScoreSubjectDto> {
    let listed: HashSet<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let mut out: Vec<FinalScoreSubjectDto> = acc
        .subjects
        .into_values()
        .map(|mut subject| {
            let can_edit = editable.contains(subject.subject_id);
            let ta_id = acc.assignment_by_subject.get(&subject.subject_id).copied();
            let sub = ta_id.and_then(|id| latest.get(&id));
            let live_slice = ta_id
                .and_then(|id| acc.live_by_assignment.get(&id))
                .map_or(&[][..], Vec::as_slice);
            subject.can_edit_manual = can_edit;
            subject.teaching_assignment_id = ta_id;
            subject.teacher_name = teacher_user_by_subject
                .get(&subject.subject_id)
                .and_then(|uid| user_names.get(uid).cloned());
            subject.submission = sub.map(|s| FinalScoreSubmissionDto {
                submitted_at: s.submitted_at,
                submitted_by_name: s
                    .submitted_by_id
                    .and_then(|uid| user_names.get(&uid).cloned()),
            });
            subject.submission_status = SubmissionStatus::of(
                sub.is_some(),
                can_edit && has_unsent_scores(live_slice, sub, &listed),
            );
            let rows = acc.rows_by_subject.get(&subject.subject_id);
            let mut students: Vec<FinalScoreStudentDto> = enrollments
                .iter()
                .map(|enr| {
                    rows.and_then(|m| m.get(&enr.id))
                        .cloned()
                        .unwrap_or_else(|| empty_student_row(enr))
                })
                .collect();
            students.sort_by(|a, b| {
                cmp_name(a.student_name.as_deref(), b.student_name.as_deref())
                    .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
            });
            subject.students = students;
            subject
        })
        .collect();
    out.sort_by(|a, b| {
        cmp_name(Some(&a.name), Some(&b.name)).then_with(|| a.subject_id.cmp(&b.subject_id))
    });
    out
}
