use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::domain::{
    GraduationCandidateDto, GraduationCandidateListDto, GraduationPreviousHoldDto,
    GraduationYearDto,
};
use crate::modules::graduations::repo::{CandidateEnrollmentRow, LatestHoldRow, queries};
use crate::modules::graduations::use_cases::unique_ids;
use crate::platform::academic_types::ClassroomDetail;
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState) -> Result<GraduationCandidateListDto, AppError> {
    let Some(academic_year) = state.academic_lookup.find_active_academic_year().await? else {
        return Ok(GraduationCandidateListDto {
            academic_year: None,
            final_grade_name: None,
            students: Vec::new(),
        });
    };

    let term = GraduationYearDto {
        id: academic_year.id,
        name: academic_year.name,
    };

    let (classrooms, semesters) = tokio::try_join!(
        state
            .academic_lookup
            .list_classrooms_by_academic_year(term.id),
        state
            .academic_lookup
            .list_semesters_by_academic_year(term.id),
    )?;

    let (final_classrooms, final_grade_name) = select_final_classrooms(&classrooms);
    if final_classrooms.is_empty() || semesters.is_empty() {
        return Ok(GraduationCandidateListDto {
            academic_year: Some(term),
            final_grade_name,
            students: Vec::new(),
        });
    }

    let semester_ids: Vec<Uuid> = semesters.iter().map(|semester| semester.id).collect();
    let classroom_ids: Vec<Uuid> = final_classrooms.keys().copied().collect();
    let enrollments =
        queries::find_candidate_enrollments(&state.pool, &semester_ids, &classroom_ids).await?;
    if enrollments.is_empty() {
        return Ok(GraduationCandidateListDto {
            academic_year: Some(term),
            final_grade_name,
            students: Vec::new(),
        });
    }

    let students = build_candidate_dtos(state, enrollments, &final_classrooms).await?;
    Ok(GraduationCandidateListDto {
        academic_year: Some(term),
        final_grade_name,
        students,
    })
}

fn select_final_classrooms(
    classrooms: &[ClassroomDetail],
) -> (HashMap<Uuid, &ClassroomDetail>, Option<String>) {
    if classrooms.is_empty() {
        return (HashMap::new(), None);
    }
    let final_level = classrooms
        .iter()
        .map(|classroom| classroom.grade_level.unwrap_or(0))
        .max()
        .unwrap_or(0);

    let mut final_grade_name = None;
    let mut map = HashMap::new();
    for classroom in classrooms {
        if classroom.grade_level == Some(final_level) {
            if final_grade_name.is_none() {
                final_grade_name.clone_from(&classroom.grade_name);
            }
            map.insert(classroom.id, classroom);
        }
    }
    (map, final_grade_name)
}

async fn build_candidate_dtos(
    state: &StudentState,
    enrollments: Vec<CandidateEnrollmentRow>,
    final_classrooms: &HashMap<Uuid, &ClassroomDetail>,
) -> Result<Vec<GraduationCandidateDto>, AppError> {
    let student_ids: Vec<Uuid> = enrollments.iter().map(|row| row.student_id).collect();
    let holds = queries::find_latest_holds_for_students(&state.pool, &student_ids).await?;
    let hold_by_student: HashMap<Uuid, LatestHoldRow> = holds
        .into_iter()
        .map(|hold| (hold.student_id, hold))
        .collect();

    let user_ids = unique_ids(enrollments.iter().map(|row| row.student_user_id));
    let hold_year_ids = unique_ids(hold_by_student.values().map(|hold| hold.academic_year_id));
    let (profiles, hold_years) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_academic_years(&hold_year_ids),
    )?;

    let year_names: HashMap<Uuid, String> = hold_years
        .into_iter()
        .map(|year| (year.id, year.name))
        .collect();

    Ok(assemble_candidates(
        enrollments,
        final_classrooms,
        &hold_by_student,
        &profiles,
        &year_names,
    ))
}

fn assemble_candidates(
    enrollments: Vec<CandidateEnrollmentRow>,
    final_classrooms: &HashMap<Uuid, &ClassroomDetail>,
    hold_by_student: &HashMap<Uuid, LatestHoldRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
    year_names: &HashMap<Uuid, String>,
) -> Vec<GraduationCandidateDto> {
    enrollments
        .into_iter()
        .filter_map(|row| {
            let classroom = final_classrooms.get(&row.classroom_id)?;
            let student_name = profiles
                .get(&row.student_user_id)
                .map_or_else(|| "-".to_owned(), |profile| profile.name.clone());
            let previous_hold =
                hold_by_student
                    .get(&row.student_id)
                    .map(|hold| GraduationPreviousHoldDto {
                        academic_year_id: hold.academic_year_id,
                        academic_year_name: year_names
                            .get(&hold.academic_year_id)
                            .cloned()
                            .unwrap_or_default(),
                        reason: hold.reason.clone(),
                        decided_at: hold.decided_at,
                    });
            Some(GraduationCandidateDto {
                student_id: row.student_id,
                student_name,
                nis: row.student_nis,
                classroom_id: classroom.id,
                classroom_name: classroom.code.clone(),
                grade_name: classroom.grade_name.clone().unwrap_or_default(),
                previous_hold,
            })
        })
        .collect()
}
