pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod get;
pub(crate) mod list;
pub(crate) mod update;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::student_parents::domain::{
    ParentRelation, StudentParentDto, StudentParentNamedRefDto, StudentParentParentDto,
    StudentParentStudentDto, StudentParentStudentUserDto, StudentParentStudentUserProfileDto,
};
use crate::modules::student_parents::repo::StudentParentRow;
use crate::platform::academic_types::{EducationSummary, OccupationSummary};
use crate::platform::profile_lookup::ProfileSummary;
use crate::shared::personal::PersonalDto;
use crate::state::StudentState;

pub(crate) fn not_found_error() -> AppError {
    AppError::not_found("STUDENT_PARENT_NOT_FOUND")
}

pub(crate) async fn decorate_rows(
    state: &StudentState,
    rows: Vec<StudentParentRow>,
) -> Result<Vec<StudentParentDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids = unique_ids(rows.iter().map(|row| row.student_user_id));
    let occupation_ids = unique_ids(rows.iter().map(|row| row.parent_occupation_id));
    let education_ids = unique_ids(rows.iter().filter_map(|row| row.parent_education_id));

    let (profiles, occupations, educations) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state
            .academic_lookup
            .list_occupations_by_ids(&occupation_ids),
        state.academic_lookup.list_educations_by_ids(&education_ids),
    )?;

    assemble_dtos(rows, &profiles, occupations, educations)
}

pub(crate) async fn decorate_with_profiles(
    state: &StudentState,
    rows: Vec<StudentParentRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> Result<Vec<StudentParentDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let occupation_ids = unique_ids(rows.iter().map(|row| row.parent_occupation_id));
    let education_ids = unique_ids(rows.iter().filter_map(|row| row.parent_education_id));

    let (occupations, educations) = tokio::try_join!(
        state
            .academic_lookup
            .list_occupations_by_ids(&occupation_ids),
        state.academic_lookup.list_educations_by_ids(&education_ids),
    )?;

    assemble_dtos(rows, profiles, occupations, educations)
}

pub(crate) async fn decorate_one(
    state: &StudentState,
    row: StudentParentRow,
) -> Result<StudentParentDto, AppError> {
    let mut items = decorate_rows(state, vec![row]).await?;
    items
        .pop()
        .ok_or_else(|| AppError::internal("missing decorated student-parent link"))
}

pub(crate) fn unique_ids(iter: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.filter(|id| seen.insert(*id)).collect()
}

fn assemble_dtos(
    rows: Vec<StudentParentRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
    occupations: Vec<OccupationSummary>,
    educations: Vec<EducationSummary>,
) -> Result<Vec<StudentParentDto>, AppError> {
    let occ_map: HashMap<Uuid, StudentParentNamedRefDto> = occupations
        .into_iter()
        .map(|item| {
            (
                item.id,
                StudentParentNamedRefDto {
                    id: item.id,
                    name: item.name,
                },
            )
        })
        .collect();
    let edu_map: HashMap<Uuid, StudentParentNamedRefDto> = educations
        .into_iter()
        .map(|item| {
            (
                item.id,
                StudentParentNamedRefDto {
                    id: item.id,
                    name: item.name,
                },
            )
        })
        .collect();

    rows.into_iter()
        .map(|row| to_dto(row, profiles, &occ_map, &edu_map))
        .collect()
}

fn to_dto(
    row: StudentParentRow,
    profiles: &HashMap<Uuid, ProfileSummary>,
    occ_map: &HashMap<Uuid, StudentParentNamedRefDto>,
    edu_map: &HashMap<Uuid, StudentParentNamedRefDto>,
) -> Result<StudentParentDto, AppError> {
    let relation = ParentRelation::parse(&row.relation)?;
    let user = profiles.get(&row.student_user_id).map(to_user_dto);
    Ok(StudentParentDto {
        id: row.id,
        student_id: row.student_id,
        parent_id: row.parent_id,
        relation,
        is_primary: row.is_primary,
        parent: Some(StudentParentParentDto {
            id: row.parent_id,
            name: row.parent_name,
            personal: Some(PersonalDto {
                nik: row.parent_nik,
                birth_place: row.parent_birth_place,
                birth_date: row.parent_birth_date.to_jiff().to_string(),
                email: row.parent_email,
                phone: row.parent_phone,
            }),
            occupation_id: row.parent_occupation_id,
            education_id: row.parent_education_id,
            occupation: occ_map.get(&row.parent_occupation_id).cloned(),
            education: row
                .parent_education_id
                .and_then(|id| edu_map.get(&id).cloned()),
        }),
        student: Some(StudentParentStudentDto {
            id: row.student_id,
            user_id: row.student_user_id,
            user,
        }),
    })
}

fn to_user_dto(profile: &ProfileSummary) -> StudentParentStudentUserDto {
    StudentParentStudentUserDto {
        id: profile.user_id,
        username: profile.username.clone(),
        is_active: profile.is_active,
        profile: Some(StudentParentStudentUserProfileDto {
            name: profile.name.clone(),
        }),
    }
}
