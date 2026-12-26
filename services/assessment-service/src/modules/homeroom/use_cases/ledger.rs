use std::collections::{BTreeMap, HashMap};

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::modules::homeroom::access::{
    HomeroomScope, ensure_homeroom_access, resolve_print_header,
};
use crate::modules::homeroom::domain::{HOMEROOM_ENROLLMENT_LIMIT, cmp_name};
use crate::modules::homeroom::dto::{LedgerDto, LedgerStudentDto, LedgerSubjectDto};
use crate::shared::attendance_days::absence_days;
use crate::shared::grading::{
    ReportCardScoreRow, SubjectGradeRow, calculate_subject_grades, class_averages,
    competition_rank, group_scores_by_subject, round2,
};
use crate::shared::grading_query::resolve_passing_scores_for_rows;
use crate::shared::report_card_builder::find_submitted_scores_batch;
use crate::shared::report_card_layout::arrange_score_subjects;
use crate::shared::report_card_types::PrintedAbsenceDto;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

struct GradedLedgerRow<'a> {
    enrollment: &'a EnrollmentSummary,
    grades: Vec<SubjectGradeRow>,
    average: Option<f64>,
    absence: PrintedAbsenceDto,
}

async fn load_layout_subjects(
    state: &AssessmentState,
    grade_id: Option<Uuid>,
) -> Result<HashMap<Uuid, LedgerSubjectDto>, AppError> {
    let Some(gid) = grade_id else {
        return Ok(HashMap::new());
    };
    let layout = state.academic.list_subject_layout(gid).await?;
    if layout.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<Uuid> = layout.into_iter().map(|r| r.subject_id).collect();
    let subjects = state.academic.list_subjects(&ids).await?;
    Ok(subjects
        .into_iter()
        .map(|s| {
            (
                s.id,
                LedgerSubjectDto {
                    subject_id: s.id,
                    name: s.name,
                    code: s.code,
                    group: None,
                },
            )
        })
        .collect())
}

fn assemble_ledger_students(
    rows: Vec<GradedLedgerRow<'_>>,
    subject_by_id: &mut HashMap<Uuid, LedgerSubjectDto>,
) -> Vec<LedgerStudentDto> {
    let averages: Vec<Option<f64>> = rows.iter().map(|row| row.average).collect();
    let ranks = competition_rank(&averages);
    let mut students: Vec<LedgerStudentDto> = rows
        .into_iter()
        .zip(ranks)
        .map(|(row, rank)| {
            let mut score_map = BTreeMap::new();
            let mut total = 0.0;
            for grade in row.grades {
                score_map.insert(grade.subject_id, grade.score_value);
                total += grade.score_value;
                subject_by_id.insert(
                    grade.subject_id,
                    LedgerSubjectDto {
                        subject_id: grade.subject_id,
                        name: grade.name,
                        code: (!grade.code.is_empty()).then_some(grade.code),
                        group: None,
                    },
                );
            }
            LedgerStudentDto {
                enrollment_id: row.enrollment.id,
                student_name: row.enrollment.student_name.clone(),
                student_nis: row.enrollment.student_nis.clone(),
                scores: score_map,
                total: round2(total),
                average: row.average,
                rank,
                absence: row.absence,
            }
        })
        .collect();
    students.sort_by(|a, b| {
        cmp_name(a.student_name.as_deref(), b.student_name.as_deref())
            .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
    students
}

fn grade_enrollments<'a>(
    enrollments: &'a [EnrollmentSummary],
    submitted: &HashMap<Uuid, Vec<ReportCardScoreRow>>,
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing: i32,
    attendance_map: &HashMap<Uuid, PrintedAbsenceDto>,
) -> Vec<GradedLedgerRow<'a>> {
    let mut rows: Vec<GradedLedgerRow<'a>> = enrollments
        .iter()
        .map(|enrollment| {
            let score_rows = submitted.get(&enrollment.id).map_or(&[][..], Vec::as_slice);
            let grouped = group_scores_by_subject(score_rows, |ta, sub_id| {
                let key = (ta.classroom.grade_id, ta.classroom.academic_year_id, sub_id);
                ta.passing_score
                    .or_else(|| passing_map.get(&key).copied())
                    .unwrap_or(default_passing)
            });
            let grades = calculate_subject_grades(&grouped);
            let absence = attendance_map
                .get(&enrollment.id)
                .copied()
                .unwrap_or_default();
            GradedLedgerRow {
                enrollment,
                grades,
                average: None,
                absence,
            }
        })
        .collect();
    let per_student: Vec<Vec<(Uuid, f64)>> = rows
        .iter()
        .map(|r| {
            r.grades
                .iter()
                .map(|g| (g.subject_id, g.score_value))
                .collect()
        })
        .collect();
    for (row, avg) in rows.iter_mut().zip(class_averages(&per_student)) {
        row.average = avg;
    }
    rows
}

fn arrange_ledger_subjects(candidates: HashMap<Uuid, LedgerSubjectDto>) -> Vec<LedgerSubjectDto> {
    arrange_score_subjects(candidates.into_values().collect())
        .into_iter()
        .map(|entry| LedgerSubjectDto {
            group: entry.parent_label,
            ..entry.subject
        })
        .collect()
}

pub(crate) async fn get_ledger(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<LedgerDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(state, user, classroom_id, semester.id, HomeroomScope::Read).await?;
    let (header, enrollments) = tokio::try_join!(
        resolve_print_header(state, classroom_id, semester.id),
        state.enrollments.list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        ),
    )?;
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let grade_id = header.classroom.as_ref().map(|c| c.grade_id);
    let (submitted, attendance_map, mut candidates) = tokio::try_join!(
        find_submitted_scores_batch(&state.pool, state.academic.as_ref(), &enrollment_ids),
        absence_days(&state.pool, &enrollment_ids),
        load_layout_subjects(state, grade_id),
    )?;
    let flat_rows: Vec<ReportCardScoreRow> = submitted.values().flatten().cloned().collect();
    let passing_map = resolve_passing_scores_for_rows(state.academic.as_ref(), &flat_rows).await?;
    let rows = grade_enrollments(
        &enrollments,
        &submitted,
        &passing_map,
        header.default_passing_score,
        &attendance_map,
    );
    let students = assemble_ledger_students(rows, &mut candidates);
    Ok(LedgerDto {
        classroom_id,
        semester_id: semester.id,
        class_name: header.class_name,
        semester_name: header.semester_name,
        academic_year_name: header.academic_year_name,
        school: header.school,
        subjects: arrange_ledger_subjects(candidates),
        students,
    })
}
