mod inputs;
mod lookups;
mod queries;
mod queries_scores;
mod recap;
mod snapshots;

use service_kit::error::AppError;
use uuid::Uuid;

pub(crate) use queries::{
    REPORT_CARD_FORMAT_SETTINGS_KEY, load_extracurricular_scores, load_homeroom_records,
    load_report_card_format_settings,
};
pub use queries_scores::find_submitted_scores_batch;
pub(crate) use queries_scores::load_cocurriculars;
pub(crate) use snapshots::{apply_published_snapshots, build_frozen_snapshots, read_snapshot};

use crate::clients::academic_lookup::{ClassroomDetail, SemesterContext};
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::shared::attendance_days::absence_days;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::resolve_passing_scores_for_rows;
use crate::shared::report_card_assemble::assemble_report_card;
use crate::shared::report_card_types::{ReportCardPrintDataDto, ReportCardPrintPart};
use crate::shared::signers::{
    HomeroomSemester, resolve_default_passing_score, resolve_homeroom_semester,
    resolve_print_school_header, resolve_signers,
};
use crate::state::AssessmentState;
use inputs::{BuildInputs, build_student_inputs, collect_prefill_ids, collect_recap_students};
use lookups::{build_context, group_achievements, load_grade_layout, load_identity};

const ENROLLMENT_LIMIT: i64 = 200;

async fn load_build_inputs(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollments: &[EnrollmentSummary],
    recap_targets: Option<&[Uuid]>,
    part: ReportCardPrintPart,
    default_passing_score: i32,
) -> Result<BuildInputs, AppError> {
    let enr_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let (saved_records, raw_ach, cocurr, rosters, extra_scores, submitted, identity) = tokio::try_join!(
        queries::load_homeroom_records(&state.pool, &enr_ids),
        state.academic.list_achievements(semester_id, &enr_ids),
        queries_scores::load_cocurriculars(&state.pool, classroom_id, semester_id, &enr_ids),
        state.academic.list_extracurricular_rosters(semester_id),
        queries::load_extracurricular_scores(&state.pool, semester_id, &enr_ids),
        queries_scores::find_submitted_scores_batch(&state.pool, state.academic.as_ref(), &enr_ids,),
        load_identity(state, enrollments, part == ReportCardPrintPart::Identity),
    )?;
    let prefill_ids = collect_prefill_ids(enrollments, &saved_records);
    let flat_rows: Vec<ReportCardScoreRow> = submitted.values().flatten().cloned().collect();
    let recap_students = collect_recap_students(enrollments, recap_targets, part);
    let (attendance, passing_map, recap) = tokio::try_join!(
        absence_days(&state.pool, &prefill_ids),
        resolve_passing_scores_for_rows(state.academic.as_ref(), &flat_rows),
        recap::build_recap_for_students(state, &recap_students, default_passing_score),
    )?;
    Ok(BuildInputs {
        submitted,
        passing_map,
        saved_records,
        rosters,
        extra_scores,
        cocurriculars: cocurr,
        achievements: group_achievements(raw_ach),
        attendance,
        identity,
        recap,
        default_passing_score,
    })
}

async fn load_classroom_roster(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    enrollment_id: Option<Uuid>,
) -> Result<
    (
        i32,
        HomeroomSemester,
        ClassroomDetail,
        Option<SemesterContext>,
        Vec<EnrollmentSummary>,
    ),
    AppError,
> {
    let academic = state.academic.as_ref();
    let (default_passing, semester) = tokio::try_join!(
        resolve_default_passing_score(academic),
        resolve_homeroom_semester(academic, semester_id),
    )?;
    let cls_ids = [classroom_id];
    let (classrooms, sem_summary, enrollments) = tokio::try_join!(
        academic.list_classrooms(&cls_ids),
        academic.find_semester(semester.id),
        state.enrollments.list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(ENROLLMENT_LIMIT),
        ),
    )?;
    let Some(classroom) = classrooms.into_iter().next() else {
        return Err(AppError::not_found("CLASS_NOT_FOUND"));
    };
    if let Some(target) = enrollment_id
        && !enrollments.iter().any(|e| e.id == target)
    {
        return Err(AppError::not_found("STUDENT_NOT_IN_CLASS"));
    }
    Ok((
        default_passing,
        semester,
        classroom,
        sem_summary,
        enrollments,
    ))
}

fn filter_students(
    assembled: Vec<crate::shared::report_card_types::PrintedStudentDto>,
    enrollment_id: Option<Uuid>,
) -> Vec<crate::shared::report_card_types::PrintedStudentDto> {
    match enrollment_id {
        Some(target) => assembled
            .into_iter()
            .filter(|s| s.enrollment_id == target)
            .collect(),
        None => assembled,
    }
}

pub(super) async fn build_live_report_card_scoped(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    enrollment_id: Option<Uuid>,
    recap_targets: Option<&[Uuid]>,
    part: ReportCardPrintPart,
) -> Result<ReportCardPrintDataDto, AppError> {
    let (default_passing, semester, classroom, sem_summary, enrollments) =
        load_classroom_roster(state, classroom_id, semester_id, enrollment_id).await?;
    let academic = state.academic.as_ref();
    let (mut inputs, (layouts, grade_subjects), settings, school) = tokio::try_join!(
        load_build_inputs(
            state,
            classroom_id,
            semester.id,
            &enrollments,
            recap_targets,
            part,
            default_passing,
        ),
        load_grade_layout(state, Some(classroom.grade_id)),
        load_report_card_format_settings(&state.pool),
        resolve_print_school_header(state.profiles.as_ref()),
    )?;
    let signers = resolve_signers(
        academic,
        state.profiles.as_ref(),
        state.employee.as_ref(),
        Some(classroom_id),
        Some(semester.id),
    )
    .await;
    let context = build_context(
        classroom,
        sem_summary,
        semester.is_even,
        layouts,
        grade_subjects,
        settings.clone(),
    );
    let assembled =
        assemble_report_card(build_student_inputs(&enrollments, &mut inputs), &context)?;
    Ok(ReportCardPrintDataDto {
        school,
        classroom_id,
        semester_id: semester.id,
        is_even_semester: semester.is_even,
        settings,
        signers,
        students: filter_students(assembled, enrollment_id),
    })
}

pub(crate) async fn build_live_report_card(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    enrollment_id: Option<Uuid>,
    part: ReportCardPrintPart,
) -> Result<ReportCardPrintDataDto, AppError> {
    build_live_report_card_scoped(
        state,
        classroom_id,
        semester_id,
        enrollment_id,
        enrollment_id.as_ref().map(std::slice::from_ref),
        part,
    )
    .await
}
