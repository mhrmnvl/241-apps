use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    ActiveEnrollmentSummaryDto, EnrollmentClassroomDto, EnrollmentClassroomGradeDto, EnrollmentDto,
    EnrollmentSemesterAcademicYearDto, EnrollmentSemesterDto, EnrollmentSemesterTypeDto,
    EnrollmentStatus, EnrollmentStudentDto, EnrollmentStudentProfileDto, EnrollmentStudentUserDto,
    classroom_display_name,
};
use crate::modules::enrollments::repo::EnrollmentRow;
use crate::platform::academic_lookup::{ClassroomDetail, SemesterContext};
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::StudentState;

pub(crate) async fn decorate_enrollments(
    state: &StudentState,
    rows: Vec<EnrollmentRow>,
) -> Result<Vec<EnrollmentDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids = unique_ids(rows.iter().map(|r| r.student_user_id));
    let classroom_ids = unique_ids(rows.iter().map(|r| r.classroom_id));
    let semester_ids = unique_ids(rows.iter().map(|r| r.semester_id));

    let (profiles, classrooms, semesters) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_classrooms_by_ids(&classroom_ids),
        state.academic_lookup.list_semesters_by_ids(&semester_ids),
    )?;

    let classroom_map: HashMap<Uuid, EnrollmentClassroomDto> = classrooms
        .into_iter()
        .map(|item| (item.id, to_classroom_dto(item)))
        .collect();
    let semester_map: HashMap<Uuid, EnrollmentSemesterDto> = semesters
        .into_iter()
        .map(|item| (item.id, to_semester_dto(item)))
        .collect();

    rows.into_iter()
        .map(|row| to_enrollment_dto(row, &profiles, &classroom_map, &semester_map))
        .collect()
}

pub(crate) async fn decorate_one(
    state: &StudentState,
    row: EnrollmentRow,
) -> Result<EnrollmentDto, AppError> {
    let mut items = decorate_enrollments(state, vec![row]).await?;
    items
        .pop()
        .ok_or_else(|| AppError::internal("missing decorated enrollment"))
}

pub(crate) async fn decorate_summaries(
    state: &StudentState,
    rows: Vec<EnrollmentRow>,
    include_personal_data: bool,
) -> Result<Vec<ActiveEnrollmentSummaryDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids = unique_ids(rows.iter().map(|r| r.student_user_id));
    let profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    rows.into_iter()
        .map(|row| {
            let profile = profiles.get(&row.student_user_id);
            to_summary_dto(row, profile, include_personal_data)
        })
        .collect()
}

pub(crate) fn to_bare_summary(row: EnrollmentRow) -> Result<ActiveEnrollmentSummaryDto, AppError> {
    to_summary_dto(row, None, false)
}

fn to_summary_dto(
    row: EnrollmentRow,
    profile: Option<&ProfileSummary>,
    include_personal_data: bool,
) -> Result<ActiveEnrollmentSummaryDto, AppError> {
    let status = EnrollmentStatus::parse(&row.status)?;
    Ok(ActiveEnrollmentSummaryDto {
        id: row.id,
        student_id: row.student_id,
        classroom_id: row.classroom_id,
        semester_id: row.semester_id,
        status: Some(status),
        student_user_id: Some(row.student_user_id),
        student_nis: Some(row.student_nis),
        student_nisn: Some(row.student_nisn),
        student_gender: profile.map(|p| p.gender.clone()),
        student_name: profile.map(|p| p.name.clone()),
        student_birth_place: profile
            .filter(|_| include_personal_data)
            .map(|p| p.birth_place.clone()),
        student_birth_date: profile
            .filter(|_| include_personal_data)
            .map(|p| p.birth_date.clone()),
    })
}

fn to_enrollment_dto(
    row: EnrollmentRow,
    profiles: &HashMap<Uuid, ProfileSummary>,
    classrooms: &HashMap<Uuid, EnrollmentClassroomDto>,
    semesters: &HashMap<Uuid, EnrollmentSemesterDto>,
) -> Result<EnrollmentDto, AppError> {
    let status = EnrollmentStatus::parse(&row.status)?;
    let user = profiles.get(&row.student_user_id).map(to_user_dto);
    Ok(EnrollmentDto {
        id: row.id,
        student_id: row.student_id,
        classroom_id: row.classroom_id,
        semester_id: row.semester_id,
        enrolled_at: row.enrolled_at.to_jiff(),
        status,
        ended_at: row.ended_at.map(jiff_sqlx::Timestamp::to_jiff),
        note: row.note,
        student: Some(EnrollmentStudentDto {
            id: row.student_id,
            user_id: row.student_user_id,
            nis: row.student_nis,
            user,
        }),
        classroom: classrooms.get(&row.classroom_id).cloned(),
        semester: semesters.get(&row.semester_id).cloned(),
    })
}

fn to_user_dto(profile: &ProfileSummary) -> EnrollmentStudentUserDto {
    EnrollmentStudentUserDto {
        id: profile.user_id,
        username: profile.username.clone(),
        is_active: profile.is_active,
        profile: Some(EnrollmentStudentProfileDto {
            name: profile.name.clone(),
        }),
    }
}

fn to_classroom_dto(classroom: ClassroomDetail) -> EnrollmentClassroomDto {
    let grade = if classroom.grade_level.is_none() && classroom.grade_name.is_none() {
        None
    } else {
        Some(EnrollmentClassroomGradeDto {
            level: classroom.grade_level.unwrap_or(0),
            name: classroom.grade_name.clone().unwrap_or_default(),
        })
    };
    let display_name = classroom_display_name(
        grade.as_ref().map(|g| g.name.as_str()),
        classroom.name.as_deref(),
    );
    EnrollmentClassroomDto {
        id: classroom.id,
        code: classroom.code,
        name: classroom.name,
        display_name,
        grade_id: classroom.grade_id,
        academic_year_id: classroom.academic_year_id,
        capacity: classroom.capacity,
        grade,
    }
}

fn to_semester_dto(semester: SemesterContext) -> EnrollmentSemesterDto {
    let semester_type = semester.type_id.map(|id| EnrollmentSemesterTypeDto {
        id,
        name: semester.type_name.unwrap_or_default(),
    });
    let academic_year = Some(EnrollmentSemesterAcademicYearDto {
        id: semester.academic_year_id,
        name: semester.academic_year_name.unwrap_or_default(),
    });
    EnrollmentSemesterDto {
        id: semester.id,
        academic_year_id: semester.academic_year_id,
        is_active: semester.is_active,
        semester_type,
        academic_year,
    }
}

fn unique_ids(iter: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.filter(|id| seen.insert(*id)).collect()
}
