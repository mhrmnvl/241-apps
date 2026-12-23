mod inputs;
mod lookups;
mod queries;
mod queries_scores;
mod rekap;
mod snapshots;

use platform_core::error::AppError;
use uuid::Uuid;

pub use queries::{
    RAPOR_FORMAT_SETTINGS_KEY, load_extracurricular_scores, load_homeroom_records,
    load_rapor_format_settings,
};
pub use queries_scores::{find_submitted_scores_batch, load_attendance_counts, load_cocurriculars};
pub use snapshots::{apply_published_snapshots, build_frozen_snapshots, read_stored_rapor};

use crate::platform::academic_lookup::{ClassroomSummary, SemesterSummary};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::resolve_passing_scores_for_rows;
use crate::shared::rapor_assemble::assemble_rapor;
use crate::shared::rapor_types::{RaporPrintDataDto, RaporPrintPart};
use crate::shared::signers::{
    HomeroomSemester, resolve_default_passing_score, resolve_homeroom_semester,
    resolve_print_school_header, resolve_signers,
};
use crate::state::AssessmentState;
use inputs::{BuildInputs, build_student_inputs, collect_prefill_ids, collect_rekap_students};
use lookups::{build_context, group_achievements, load_grade_layout, load_identitas};

const CLASS_NOT_FOUND_MSG: &str = "Classroom not found";
const ENROLLMENT_NOT_IN_CLASS_MSG: &str = "Enrollment does not belong to this classroom";
const ENROLLMENT_LIMIT: i64 = 200;

async fn load_build_inputs(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollments: &[EnrollmentSummary],
    rekap_targets: Option<&[Uuid]>,
    part: RaporPrintPart,
    default_passing_score: i32,
) -> Result<BuildInputs, AppError> {
    let enr_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let (saved_records, raw_ach, cocurr, rosters, extra_scores, submitted, identitas) = tokio::try_join!(
        queries::load_homeroom_records(&state.pool, &enr_ids),
        state.academic.list_achievements(semester_id, &enr_ids),
        queries_scores::load_cocurriculars(&state.pool, classroom_id, semester_id, &enr_ids),
        state.academic.list_extracurricular_rosters(semester_id),
        queries::load_extracurricular_scores(&state.pool, semester_id, &enr_ids),
        queries_scores::find_submitted_scores_batch(&state.pool, state.academic.as_ref(), &enr_ids,),
        load_identitas(state, enrollments, part == RaporPrintPart::Identitas),
    )?;
    let prefill_ids = collect_prefill_ids(enrollments, &saved_records);
    let flat_rows: Vec<ReportCardScoreRow> = submitted.values().flatten().cloned().collect();
    let rekap_students = collect_rekap_students(enrollments, rekap_targets, part);
    let (attendance, passing_map, rekap) = tokio::try_join!(
        queries_scores::load_attendance_counts(&state.pool, &prefill_ids),
        resolve_passing_scores_for_rows(state.academic.as_ref(), &flat_rows),
        rekap::build_rekap_for_students(state, &rekap_students, default_passing_score),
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
        identitas,
        rekap,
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
        ClassroomSummary,
        Option<SemesterSummary>,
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
        return Err(AppError::not_found(CLASS_NOT_FOUND_MSG));
    };
    if let Some(target) = enrollment_id
        && !enrollments.iter().any(|e| e.id == target)
    {
        return Err(AppError::not_found(ENROLLMENT_NOT_IN_CLASS_MSG));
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
    assembled: Vec<crate::shared::rapor_types::PrintedStudentDto>,
    enrollment_id: Option<Uuid>,
) -> Vec<crate::shared::rapor_types::PrintedStudentDto> {
    match enrollment_id {
        Some(target) => assembled
            .into_iter()
            .filter(|s| s.enrollment_id == target)
            .collect(),
        None => assembled,
    }
}

pub(super) async fn build_live_rapor_scoped(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    enrollment_id: Option<Uuid>,
    rekap_targets: Option<&[Uuid]>,
    part: RaporPrintPart,
) -> Result<RaporPrintDataDto, AppError> {
    let (default_passing, semester, classroom, sem_summary, enrollments) =
        load_classroom_roster(state, classroom_id, semester_id, enrollment_id).await?;
    let academic = state.academic.as_ref();
    let (mut inputs, (layouts, grade_subjects), settings, school) = tokio::try_join!(
        load_build_inputs(
            state,
            classroom_id,
            semester.id,
            &enrollments,
            rekap_targets,
            part,
            default_passing,
        ),
        load_grade_layout(state, classroom.grade_id),
        load_rapor_format_settings(&state.pool),
        resolve_print_school_header(academic),
    )?;
    let signers = resolve_signers(
        academic,
        state.profiles.as_ref(),
        state.hr.as_ref(),
        state.principal_role_code.as_deref(),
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
    let assembled = assemble_rapor(build_student_inputs(&enrollments, &mut inputs), &context)?;
    Ok(RaporPrintDataDto {
        school,
        classroom_id,
        semester_id: semester.id,
        is_even_semester: semester.is_even,
        settings,
        signers,
        students: filter_students(assembled, enrollment_id),
    })
}

pub async fn build_live_rapor(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    enrollment_id: Option<Uuid>,
    part: RaporPrintPart,
) -> Result<RaporPrintDataDto, AppError> {
    build_live_rapor_scoped(
        state,
        classroom_id,
        semester_id,
        enrollment_id,
        enrollment_id.as_ref().map(std::slice::from_ref),
        part,
    )
    .await
}
