use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::{
    FamilyStatus, StudentDto, StudentEnrollmentClassroomDto, StudentEnrollmentItemDto,
    StudentGradeDto, StudentStatus, StudentUserDto, StudentUserProfileDto,
};
use crate::modules::students::repo::StudentWithEnrollments;
use crate::platform::academic_lookup::GradeSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::shared::personal::PersonalDto;
use crate::state::StudentState;

pub(crate) async fn decorate_students(
    state: &StudentState,
    rows: Vec<StudentWithEnrollments>,
) -> Result<Vec<StudentDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids = unique_ids(rows.iter().map(|r| r.student.user_id));
    let grade_ids = unique_ids(rows.iter().filter_map(|r| r.student.grade_id));
    let classroom_ids = unique_ids(
        rows.iter()
            .flat_map(|r| r.enrollment_classroom_ids.iter().copied()),
    );

    let (profiles, grades, classrooms) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_grades_by_ids(&grade_ids),
        state.academic_lookup.list_classrooms_by_ids(&classroom_ids),
    )?;

    let grade_map: HashMap<Uuid, StudentGradeDto> = grades
        .into_iter()
        .map(|grade| (grade.id, to_grade_dto(grade)))
        .collect();
    let classroom_codes: HashMap<Uuid, String> = classrooms
        .into_iter()
        .map(|classroom| (classroom.id, classroom.code))
        .collect();

    rows.into_iter()
        .map(|row| to_student_dto(row, &profiles, &grade_map, &classroom_codes))
        .collect()
}

pub(crate) async fn decorate_one(
    state: &StudentState,
    row: StudentWithEnrollments,
) -> Result<StudentDto, AppError> {
    let mut items = decorate_students(state, vec![row]).await?;
    items
        .pop()
        .ok_or_else(|| AppError::internal("missing decorated student"))
}

pub(crate) fn filter_students(
    items: Vec<StudentDto>,
    search: Option<&str>,
    is_active: Option<bool>,
) -> Vec<StudentDto> {
    let needle = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);
    items
        .into_iter()
        .filter(|item| matches_filters(item, needle.as_deref(), is_active))
        .collect()
}

fn matches_filters(item: &StudentDto, needle: Option<&str>, is_active: Option<bool>) -> bool {
    if let Some(expected) = is_active
        && item.user.is_active != expected
    {
        return false;
    }
    let Some(query) = needle else {
        return true;
    };
    if [&item.nis, &item.nisn, &item.user.username]
        .iter()
        .any(|text| text.to_lowercase().contains(query))
    {
        return true;
    }
    item.user
        .profile
        .as_ref()
        .and_then(|p| p.name.as_deref())
        .is_some_and(|name| name.to_lowercase().contains(query))
}

fn to_student_dto(
    row: StudentWithEnrollments,
    profiles: &HashMap<Uuid, ProfileSummary>,
    grades: &HashMap<Uuid, StudentGradeDto>,
    classroom_codes: &HashMap<Uuid, String>,
) -> Result<StudentDto, AppError> {
    let student = row.student;
    let status = StudentStatus::parse(&student.status)?;
    let family_status = student
        .family_status
        .as_deref()
        .map(FamilyStatus::parse)
        .transpose()?;
    let profile = profiles.get(&student.user_id);
    let user = profile.map_or_else(
        || StudentUserDto {
            id: student.user_id,
            username: String::new(),
            is_active: false,
            profile: None,
        },
        to_user_dto,
    );
    let grade = student.grade_id.and_then(|gid| grades.get(&gid).cloned());
    let enrollments = row
        .enrollment_classroom_ids
        .into_iter()
        .map(|cid| StudentEnrollmentItemDto {
            classroom: StudentEnrollmentClassroomDto {
                code: classroom_codes.get(&cid).cloned().unwrap_or_default(),
            },
        })
        .collect();

    Ok(StudentDto {
        id: student.id,
        user_id: student.user_id,
        nis: student.nis,
        nisn: student.nisn,
        status,
        grade_id: student.grade_id,
        child_order: student.child_order,
        sibling_count: student.sibling_count,
        family_status,
        previous_school_name: student.previous_school_name,
        previous_school_npsn: student.previous_school_npsn,
        previous_school_address: student.previous_school_address,
        admitted_at: student.admitted_at.map(jiff_sqlx::Date::to_jiff),
        admitted_grade_id: student.admitted_grade_id,
        user,
        personal: profile.map(to_personal_dto),
        grade,
        enrollments,
    })
}

fn to_user_dto(profile: &ProfileSummary) -> StudentUserDto {
    StudentUserDto {
        id: profile.user_id,
        username: profile.username.clone(),
        is_active: profile.is_active,
        profile: Some(StudentUserProfileDto {
            name: Some(profile.name.clone()),
            gender: Some(profile.gender.clone()),
        }),
    }
}

fn to_personal_dto(profile: &ProfileSummary) -> PersonalDto {
    PersonalDto {
        nik: profile.nik.clone(),
        birth_place: profile.birth_place.clone(),
        birth_date: profile.birth_date.clone(),
        email: profile.email.clone(),
        phone: profile.phone.clone(),
    }
}

fn to_grade_dto(grade: GradeSummary) -> StudentGradeDto {
    StudentGradeDto {
        id: grade.id,
        name: grade.name.unwrap_or_default(),
        level: grade.level,
    }
}

pub(crate) fn unique_ids(iter: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.filter(|id| seen.insert(*id)).collect()
}
