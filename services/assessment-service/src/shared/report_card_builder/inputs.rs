use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::lookups::IdentityLookups;
use crate::clients::academic_lookup::ExtracurricularRoster;
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::shared::grading::{
    ReportCardScoreRow, calculate_subject_grades, group_scores_by_subject,
};
use crate::shared::report_card_assemble::{
    ReportCardExtracurricularInput, ReportCardHomeroomRecord, ReportCardStudentInput,
    ReportCardStudentSubjectInput, personal_data_of,
};
use crate::shared::report_card_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, RecapScores,
    ReportCardPrintPart, StudentPersonalDataDto,
};
use crate::shared::types::PredicateLetter;

pub(super) fn collect_prefill_ids(
    enrollments: &[EnrollmentSummary],
    saved: &HashMap<Uuid, ReportCardHomeroomRecord>,
) -> Vec<Uuid> {
    enrollments
        .iter()
        .filter(|e| {
            saved.get(&e.id).is_none_or(|r| {
                r.sick_days.is_none() || r.excused_days.is_none() || r.absent_days.is_none()
            })
        })
        .map(|e| e.id)
        .collect()
}

pub(super) fn collect_recap_students(
    enrollments: &[EnrollmentSummary],
    recap_targets: Option<&[Uuid]>,
    part: ReportCardPrintPart,
) -> Vec<Uuid> {
    if part != ReportCardPrintPart::Recap {
        return Vec::new();
    }
    let wanted: Option<HashSet<Uuid>> = recap_targets.map(|ids| ids.iter().copied().collect());
    enrollments
        .iter()
        .filter(|e| wanted.as_ref().is_none_or(|set| set.contains(&e.id)))
        .map(|e| e.student_id)
        .collect()
}

pub(super) struct BuildInputs {
    pub submitted: HashMap<Uuid, Vec<ReportCardScoreRow>>,
    pub passing_map: HashMap<(Uuid, Uuid, Uuid), i32>,
    pub saved_records: HashMap<Uuid, ReportCardHomeroomRecord>,
    pub rosters: Vec<ExtracurricularRoster>,
    pub extra_scores: HashMap<(Uuid, Uuid), (Option<PredicateLetter>, Option<String>)>,
    pub cocurriculars: HashMap<Uuid, Vec<PrintedCocurricularDto>>,
    pub achievements: HashMap<Uuid, Vec<PrintedAchievementDto>>,
    pub attendance: HashMap<Uuid, PrintedAbsenceDto>,
    pub identity: IdentityLookups,
    pub recap: HashMap<Uuid, RecapScores>,
    pub default_passing_score: i32,
}

fn cmp_student_name(a: &str, b: &str) -> Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

fn grade_student_subjects(
    enr_id: Uuid,
    inputs: &BuildInputs,
) -> Vec<ReportCardStudentSubjectInput> {
    let rows = inputs.submitted.get(&enr_id).map_or(&[][..], Vec::as_slice);
    let grouped = group_scores_by_subject(rows, |assignment, subject_id| {
        assignment
            .passing_score
            .or_else(|| {
                inputs
                    .passing_map
                    .get(&(
                        assignment.classroom.grade_id,
                        assignment.classroom.academic_year_id,
                        subject_id,
                    ))
                    .copied()
            })
            .unwrap_or(inputs.default_passing_score)
    });
    calculate_subject_grades(&grouped)
        .into_iter()
        .map(|row| ReportCardStudentSubjectInput {
            subject_id: row.subject_id,
            name: row.name,
            code: (!row.code.is_empty()).then_some(row.code),
            score_value: row.score_value,
            predicate: row.predicate,
            description: row.competency.unwrap_or_default(),
        })
        .collect()
}

fn reconcile_extras(enr_id: Uuid, inputs: &BuildInputs) -> Vec<ReportCardExtracurricularInput> {
    inputs
        .rosters
        .iter()
        .filter(|roster| roster.enrollment_ids.contains(&enr_id))
        .map(|roster| {
            let (grade, description) = inputs
                .extra_scores
                .get(&(roster.id, enr_id))
                .cloned()
                .unwrap_or((None, None));
            ReportCardExtracurricularInput {
                name: roster.name.clone(),
                grade,
                description,
            }
        })
        .collect()
}

fn resolve_student_personal_data(
    enr: &EnrollmentSummary,
    identity: &IdentityLookups,
) -> StudentPersonalDataDto {
    if identity.profiles.is_empty()
        && identity.personal_data.is_empty()
        && identity.addresses.is_empty()
    {
        return StudentPersonalDataDto::default();
    }
    let profile = enr
        .student_user_id
        .and_then(|uid| identity.profiles.get(&uid));
    let address = enr
        .student_user_id
        .and_then(|uid| identity.addresses.get(&uid))
        .map(String::as_str);
    personal_data_of(
        profile,
        identity.personal_data.get(&enr.student_id),
        address,
    )
}

pub(super) fn build_student_inputs(
    enrollments: &[EnrollmentSummary],
    inputs: &mut BuildInputs,
) -> Vec<ReportCardStudentInput> {
    let mut students: Vec<ReportCardStudentInput> = enrollments
        .iter()
        .map(|enr| {
            let subjects = grade_student_subjects(enr.id, inputs);
            let mut record = inputs.saved_records.remove(&enr.id).unwrap_or_default();
            record.extracurriculars = reconcile_extras(enr.id, inputs);
            let counts = inputs.attendance.get(&enr.id).copied().unwrap_or_default();
            let absence = PrintedAbsenceDto {
                sick_days: record.sick_days.unwrap_or(counts.sick_days),
                excused_days: record.excused_days.unwrap_or(counts.excused_days),
                absent_days: record.absent_days.unwrap_or(counts.absent_days),
            };
            ReportCardStudentInput {
                enrollment_id: enr.id,
                student_name: enr.student_name.clone().unwrap_or_else(|| "-".to_owned()),
                student_nis: enr.student_nis.clone().unwrap_or_else(|| "-".to_owned()),
                student_nisn: enr.student_nisn.clone(),
                subjects,
                absence,
                achievements: inputs.achievements.remove(&enr.id).unwrap_or_default(),
                cocurriculars: inputs.cocurriculars.remove(&enr.id).unwrap_or_default(),
                recap: inputs
                    .recap
                    .get(&enr.student_id)
                    .cloned()
                    .unwrap_or_default(),
                personal_data: resolve_student_personal_data(enr, &inputs.identity),
                record,
            }
        })
        .collect();
    students.sort_by(|a, b| {
        cmp_student_name(&a.student_name, &b.student_name)
            .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
    students
}
