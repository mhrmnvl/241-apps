use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::report_cards::dtos::MyLearningSummaryDto;
use crate::platform::academic_lookup::{
    ExtracurricularRoster, SemesterContext, StudentAchievement,
};
use crate::shared::attendance_days::absence_days;
use crate::shared::conduct_words::word_of;
use crate::shared::rapor_assemble::build_personality;
use crate::shared::rapor_builder::{
    load_cocurriculars, load_extracurricular_scores, load_homeroom_records,
    load_rapor_format_settings,
};
use crate::shared::rapor_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedExtracurricularDto,
};
use crate::shared::types::{PredicateLetter, PredicateWord};
use crate::state::AssessmentState;

fn semester_label(semester: Option<&SemesterContext>) -> (Option<String>, Option<String>) {
    let Some(sem) = semester else {
        return (None, None);
    };
    let year = sem.academic_year_name.clone();
    let term = sem.type_name.as_deref().map(|t| match t {
        "ODD" => "Ganjil".to_owned(),
        "EVEN" => "Genap".to_owned(),
        other => other.to_owned(),
    });
    (year, term)
}

type ExtraScoreMap = HashMap<(Uuid, Uuid), (Option<PredicateLetter>, Option<String>)>;

fn map_extracurriculars(
    enrollment_id: Uuid,
    rosters: Vec<ExtracurricularRoster>,
    scores: &ExtraScoreMap,
    words: &[PredicateWord],
) -> Vec<PrintedExtracurricularDto> {
    rosters
        .into_iter()
        .filter(|roster| roster.enrollment_ids.contains(&enrollment_id))
        .map(|roster| {
            let (grade, description) = scores
                .get(&(roster.id, enrollment_id))
                .cloned()
                .unwrap_or((None, None));
            PrintedExtracurricularDto {
                name: roster.name,
                predicate: grade.map(|g| g.as_str().to_owned()),
                word: word_of(grade, words),
                description,
            }
        })
        .collect()
}

fn map_achievements(rows: Vec<StudentAchievement>) -> Vec<PrintedAchievementDto> {
    rows.into_iter()
        .map(|row| PrintedAchievementDto {
            name: row.name,
            level: row.level_name,
            rank: row.rank,
            field: row.field_name,
        })
        .collect()
}

async fn resolve_absence(
    state: &AssessmentState,
    enrollment_id: Uuid,
    sick_days: Option<i32>,
    excused_days: Option<i32>,
    absent_days: Option<i32>,
) -> Result<PrintedAbsenceDto, AppError> {
    let fallback = if sick_days.is_none() || excused_days.is_none() || absent_days.is_none() {
        absence_days(&state.pool, &[enrollment_id])
            .await?
            .remove(&enrollment_id)
            .unwrap_or_default()
    } else {
        PrintedAbsenceDto::default()
    };
    Ok(PrintedAbsenceDto {
        sick_days: sick_days.unwrap_or(fallback.sick_days),
        excused_days: excused_days.unwrap_or(fallback.excused_days),
        absent_days: absent_days.unwrap_or(fallback.absent_days),
    })
}

async fn load_summary_for_enrollment(
    state: &AssessmentState,
    enrollment_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    active_semester: Option<&SemesterContext>,
) -> Result<MyLearningSummaryDto, AppError> {
    let enr_ids = [enrollment_id];
    let cls_ids = [classroom_id];
    let (mut records, extra_scores, mut cocurr_map, rosters, achievements, classrooms, settings) =
        tokio::try_join!(
            load_homeroom_records(&state.pool, &enr_ids),
            load_extracurricular_scores(&state.pool, semester_id, &enr_ids),
            load_cocurriculars(&state.pool, classroom_id, semester_id, &enr_ids),
            state.academic.list_extracurricular_rosters(semester_id),
            state.academic.list_achievements(semester_id, &enr_ids),
            state.academic.list_classrooms(&cls_ids),
            load_rapor_format_settings(&state.pool),
        )?;
    let record = records.remove(&enrollment_id).unwrap_or_default();
    let absence = resolve_absence(
        state,
        enrollment_id,
        record.sick_days,
        record.excused_days,
        record.absent_days,
    )
    .await?;
    let (academic_year_name, semester_name) = semester_label(active_semester);
    let classroom_code = classrooms.into_iter().next().map(|c| c.code);
    Ok(MyLearningSummaryDto {
        semester_id: Some(semester_id),
        academic_year_name,
        semester_name,
        classroom_code,
        absence,
        personality: build_personality(&record, &settings.conduct_scale),
        homeroom_note: record.homeroom_note,
        extracurriculars: map_extracurriculars(
            enrollment_id,
            rosters,
            &extra_scores,
            &settings.conduct_scale,
        ),
        cocurriculars: cocurr_map.remove(&enrollment_id).unwrap_or_default(),
        cocurricular_note: record.cocurricular_note,
        achievements: map_achievements(achievements),
    })
}

pub(crate) async fn get_my_learning_summary(
    state: &AssessmentState,
    user: &AuthenticatedUser,
) -> Result<MyLearningSummaryDto, AppError> {
    let user_uuid = user.user_uuid()?;
    let (student_id, active_semester) = tokio::try_join!(
        state.students.find_student_id_by_user_id(user_uuid),
        state.academic.find_active_semester(),
    )?;
    let Some(student_id) = student_id else {
        return Ok(MyLearningSummaryDto::default());
    };
    let semester_id = active_semester.as_ref().map(|s| s.id);
    let Some(enrollment) = state
        .enrollments
        .find_active_by_student(student_id, semester_id)
        .await?
    else {
        return Ok(MyLearningSummaryDto::default());
    };
    load_summary_for_enrollment(
        state,
        enrollment.id,
        enrollment.classroom_id,
        enrollment.semester_id,
        active_semester.as_ref(),
    )
    .await
}
