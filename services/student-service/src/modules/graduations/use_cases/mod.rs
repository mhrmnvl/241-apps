pub(crate) mod bulk_graduate;
pub(crate) mod candidates;
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod get;
pub(crate) mod holds;
pub(crate) mod list;
pub(crate) mod update;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::graduations::domain::{
    GraduationStudentDto, GraduationStudentProfileDto, GraduationStudentUserDto, GraduationYearDto,
    StudentGraduationDto,
};
use crate::modules::graduations::repo::GraduationRow;
use crate::platform::academic_types::AcademicYearSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::StudentState;

pub(crate) fn not_found_error() -> AppError {
    AppError::not_found("Graduation record not found")
}

pub(crate) fn unique_ids(iter: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.filter(|id| seen.insert(*id)).collect()
}

pub(crate) async fn decorate_rows(
    state: &StudentState,
    rows: Vec<GraduationRow>,
) -> Result<Vec<StudentGraduationDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let user_ids = unique_ids(rows.iter().map(|row| row.student_user_id));
    let year_ids = unique_ids(rows.iter().map(|row| row.academic_year_id));
    let (profiles, years) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state.academic_lookup.list_academic_years(&year_ids),
    )?;
    Ok(assemble_dtos(rows, &profiles, years))
}

pub(crate) async fn decorate_with_profiles(
    state: &StudentState,
    rows: Vec<GraduationRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> Result<Vec<StudentGraduationDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let year_ids = unique_ids(rows.iter().map(|row| row.academic_year_id));
    let years = state.academic_lookup.list_academic_years(&year_ids).await?;
    Ok(assemble_dtos(rows, profiles, years))
}

pub(crate) async fn decorate_one(
    state: &StudentState,
    row: GraduationRow,
) -> Result<StudentGraduationDto, AppError> {
    let mut items = decorate_rows(state, vec![row]).await?;
    items
        .pop()
        .ok_or_else(|| AppError::internal("missing decorated graduation record"))
}

fn assemble_dtos(
    rows: Vec<GraduationRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
    years: Vec<AcademicYearSummary>,
) -> Vec<StudentGraduationDto> {
    let year_map: HashMap<Uuid, GraduationYearDto> = years
        .into_iter()
        .map(|year| {
            (
                year.id,
                GraduationYearDto {
                    id: year.id,
                    name: year.name,
                },
            )
        })
        .collect();

    rows.into_iter()
        .map(|row| {
            let user = profiles.get(&row.student_user_id).map(to_user_dto);
            let academic_year = year_map.get(&row.academic_year_id).cloned();
            StudentGraduationDto {
                id: row.id,
                student_id: row.student_id,
                academic_year_id: row.academic_year_id,
                graduation_date: row.graduation_date.map(jiff_sqlx::Date::to_jiff),
                certificate_no: row.certificate_no,
                note: row.note,
                created_at: row.created_at.to_jiff(),
                updated_at: row.updated_at.to_jiff(),
                student: Some(GraduationStudentDto {
                    id: row.student_id,
                    user_id: row.student_user_id,
                    user,
                }),
                academic_year,
            }
        })
        .collect()
}

fn to_user_dto(profile: &ProfileSummary) -> GraduationStudentUserDto {
    GraduationStudentUserDto {
        id: profile.user_id,
        identifier: profile.identifier.clone(),
        is_active: profile.is_active,
        profile: Some(GraduationStudentProfileDto {
            name: profile.name.clone(),
        }),
    }
}
