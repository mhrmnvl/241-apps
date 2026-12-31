mod curriculum_queries;
mod extracurriculars;
pub(super) mod lists;
pub(super) mod timetable;

use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use self::curriculum_queries::{GradeYearRow, fetch_curriculum_subject_ids, fetch_grade_year_rows};
use self::extracurriculars::fetch_active_extracurriculars;
use super::dto::{
    RawAcademicPublicSummary, RawActiveAcademicYear, RawActiveClassroom, RawActiveCurriculum,
    RawGradeAcademicYear, RawGradeCurriculum, RawGradeRef,
};
use crate::shared::subject_order::list_subject_places;

#[derive(FromRow)]
struct ActiveYearRow {
    id: Uuid,
    name: String,
}

#[derive(FromRow)]
struct ClassroomRow {
    code: String,
    name: Option<String>,
    grade_level: i32,
    grade_name: String,
}

async fn fetch_active_academic_year(pool: &PgPool) -> Result<Option<ActiveYearRow>, AppError> {
    let row = sqlx::query_as(
        "SELECT id, name
         FROM academic_years
         WHERE is_active = true AND deleted_at IS NULL
         ORDER BY start_year DESC
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

async fn fetch_active_curricula(
    pool: &PgPool,
    year_id: Uuid,
) -> Result<Vec<RawActiveCurriculum>, AppError> {
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT name
         FROM curricula
         WHERE academic_year_id = $1 AND is_active = true AND deleted_at IS NULL
         ORDER BY name ASC",
    )
    .bind(year_id)
    .fetch_all(pool)
    .await?;
    Ok(names
        .into_iter()
        .map(|name| RawActiveCurriculum { name })
        .collect())
}

async fn fetch_active_classrooms(
    pool: &PgPool,
    year_id: Uuid,
) -> Result<Vec<RawActiveClassroom>, AppError> {
    let rows: Vec<ClassroomRow> = sqlx::query_as(
        "SELECT cl.code, cl.name, g.level AS grade_level, g.name AS grade_name
         FROM classrooms cl
         INNER JOIN grades g ON g.id = cl.grade_id
         WHERE cl.academic_year_id = $1
           AND cl.is_active = true
           AND cl.deleted_at IS NULL
           AND g.is_active = true
           AND g.deleted_at IS NULL
         ORDER BY g.level ASC, length(cl.code) ASC, cl.code ASC, cl.name ASC",
    )
    .bind(year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| RawActiveClassroom {
            code: row.code,
            name: row.name,
            grade_level: row.grade_level,
            grade_name: row.grade_name,
        })
        .collect())
}

fn assemble_grade_years(
    grade_rows: Vec<GradeYearRow>,
    subject_ids: &HashMap<Uuid, HashSet<Uuid>>,
) -> Vec<RawGradeAcademicYear> {
    grade_rows
        .into_iter()
        .map(|row| RawGradeAcademicYear {
            grade: RawGradeRef {
                id: row.grade_id,
                name: row.grade_name,
                level: row.grade_level,
            },
            curriculum: Some(RawGradeCurriculum {
                name: row.curriculum_name,
                is_active: row.curriculum_is_active,
                is_deleted: row.curriculum_deleted,
                subject_ids: subject_ids
                    .get(&row.curriculum_id)
                    .cloned()
                    .unwrap_or_default(),
            }),
        })
        .collect()
}

pub(crate) async fn load_raw_summary(pool: &PgPool) -> Result<RawAcademicPublicSummary, AppError> {
    let (active_year, extracurriculars) = tokio::try_join!(
        fetch_active_academic_year(pool),
        fetch_active_extracurriculars(pool),
    )?;
    let Some(year) = active_year else {
        return Ok(RawAcademicPublicSummary {
            extracurriculars,
            ..RawAcademicPublicSummary::default()
        });
    };

    let (active_curricula, grade_rows, subject_places, classrooms) = tokio::try_join!(
        fetch_active_curricula(pool, year.id),
        fetch_grade_year_rows(pool, year.id),
        list_subject_places(pool),
        fetch_active_classrooms(pool, year.id),
    )?;
    let curriculum_ids: Vec<Uuid> = grade_rows
        .iter()
        .filter(|row| row.curriculum_is_active && !row.curriculum_deleted)
        .map(|row| row.curriculum_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let subject_ids = fetch_curriculum_subject_ids(pool, &curriculum_ids).await?;
    let grade_academic_years = assemble_grade_years(grade_rows, &subject_ids);

    Ok(RawAcademicPublicSummary {
        academic_year: Some(RawActiveAcademicYear { name: year.name }),
        active_curricula,
        grade_academic_years,
        subject_places,
        classrooms,
        extracurriculars,
    })
}
