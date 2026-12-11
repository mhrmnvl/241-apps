pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod get;
pub(crate) mod list;
pub(crate) mod update;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::parents::domain::{
    IncomeRange, ParentCountDto, ParentDto, ParentNamedRefDto, ParentOccupationCountDto,
    ParentStudentLinkDto,
};
use crate::modules::parents::repo::{self, ParentRow};
use crate::platform::academic_types::{EducationSummary, OccupationSummary};
use crate::state::StudentState;

pub(crate) fn duplicate_nik_error(nik: &str) -> AppError {
    AppError::conflict(
        "DUPLICATE_NIK",
        format!("NIK \"{nik}\" is already registered"),
    )
}

pub(crate) fn not_found_error(id: Uuid) -> AppError {
    AppError::not_found(format!("Parent with ID {id} not found"))
}

pub(crate) async fn require_active_occupation(
    state: &StudentState,
    occupation_id: Uuid,
) -> Result<OccupationSummary, AppError> {
    let occupation = state
        .academic_lookup
        .find_occupation(occupation_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found(format!("Occupation with ID {occupation_id} not found"))
        })?;
    if !occupation.is_active {
        return Err(AppError::conflict(
            "INACTIVE_OCCUPATION",
            format!(
                "Occupation \"{}\" is inactive and cannot be assigned",
                occupation.name
            ),
        ));
    }
    Ok(occupation)
}

pub(crate) async fn count_by_occupation(
    state: &StudentState,
    occupation_id: Uuid,
) -> Result<ParentOccupationCountDto, AppError> {
    let count = repo::count_by_occupation(&state.pool, occupation_id).await?;
    Ok(ParentOccupationCountDto { count })
}

pub(crate) async fn decorate_list(
    state: &StudentState,
    rows: Vec<ParentRow>,
) -> Result<Vec<ParentDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let occupation_ids = unique_ids(rows.iter().map(|row| row.occupation_id));
    let education_ids = unique_ids(rows.iter().filter_map(|row| row.education_id));
    let (occupations, educations) = tokio::try_join!(
        state
            .academic_lookup
            .list_occupations_by_ids(&occupation_ids),
        state.academic_lookup.list_educations_by_ids(&education_ids),
    )?;
    let occ_map: HashMap<Uuid, ParentNamedRefDto> = occupations
        .into_iter()
        .map(|item| (item.id, occupation_ref(item)))
        .collect();
    let edu_map: HashMap<Uuid, ParentNamedRefDto> = educations
        .into_iter()
        .map(|item| (item.id, education_ref(item)))
        .collect();
    rows.into_iter()
        .map(|row| to_parent_dto(row, &occ_map, &edu_map, None))
        .collect()
}

pub(crate) async fn decorate_one(
    state: &StudentState,
    row: ParentRow,
    known_occupation: Option<OccupationSummary>,
    students: Option<Vec<ParentStudentLinkDto>>,
) -> Result<ParentDto, AppError> {
    let edu_ids: Vec<Uuid> = row.education_id.into_iter().collect();
    let (occ_map, educations) = if let Some(occ) = known_occupation {
        let mut map = HashMap::with_capacity(1);
        map.insert(occ.id, occupation_ref(occ));
        let educations = state
            .academic_lookup
            .list_educations_by_ids(&edu_ids)
            .await?;
        (map, educations)
    } else {
        let occ_ids = [row.occupation_id];
        let (occupations, educations) = tokio::try_join!(
            state.academic_lookup.list_occupations_by_ids(&occ_ids),
            state.academic_lookup.list_educations_by_ids(&edu_ids),
        )?;
        let map = occupations
            .into_iter()
            .map(|item| (item.id, occupation_ref(item)))
            .collect();
        (map, educations)
    };
    let edu_map: HashMap<Uuid, ParentNamedRefDto> = educations
        .into_iter()
        .map(|item| (item.id, education_ref(item)))
        .collect();
    to_parent_dto(row, &occ_map, &edu_map, students)
}

fn to_parent_dto(
    row: ParentRow,
    occ_map: &HashMap<Uuid, ParentNamedRefDto>,
    edu_map: &HashMap<Uuid, ParentNamedRefDto>,
    students: Option<Vec<ParentStudentLinkDto>>,
) -> Result<ParentDto, AppError> {
    let income = row.income.as_deref().map(IncomeRange::parse).transpose()?;
    let student_parents = students.as_ref().map_or(row.student_parents_count, |list| {
        i64::try_from(list.len()).unwrap_or(row.student_parents_count)
    });
    Ok(ParentDto {
        id: row.id,
        name: row.name,
        nik: row.nik,
        birth_place: row.birth_place,
        birth_date: row.birth_date.to_jiff(),
        email: row.email,
        phone: row.phone,
        occupation_id: row.occupation_id,
        education_id: row.education_id,
        income,
        occupation: occ_map.get(&row.occupation_id).cloned(),
        education: row.education_id.and_then(|id| edu_map.get(&id).cloned()),
        students,
        count: Some(ParentCountDto { student_parents }),
    })
}

fn occupation_ref(item: OccupationSummary) -> ParentNamedRefDto {
    ParentNamedRefDto {
        id: item.id,
        name: item.name,
    }
}

fn education_ref(item: EducationSummary) -> ParentNamedRefDto {
    ParentNamedRefDto {
        id: item.id,
        name: item.name,
    }
}

fn unique_ids(iter: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.filter(|id| seen.insert(*id)).collect()
}
