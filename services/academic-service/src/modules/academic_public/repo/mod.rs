mod curriculum_queries;

use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use self::curriculum_queries::{
    GradeYearRow, fetch_active_subjects, fetch_curriculum_subjects_map,
    fetch_grade_subject_layouts, fetch_grade_year_rows,
};
use super::dtos::{
    RawAcademicPublicSummary, RawActiveAcademicYear, RawActiveClassroom, RawActiveCurriculum,
    RawActiveExtracurricular, RawCurriculumSubject, RawGradeAcademicYear, RawGradeCurriculum,
    RawGradeRef,
};

#[derive(FromRow)]
struct ActiveYearRow {
    id: Uuid,
    name: String,
}

#[derive(FromRow)]
struct ExtracurricularRow {
    id: Uuid,
    name: String,
    description: Option<String>,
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

async fn fetch_active_extracurriculars(
    pool: &PgPool,
) -> Result<Vec<RawActiveExtracurricular>, AppError> {
    let rows: Vec<ExtracurricularRow> = sqlx::query_as(
        "SELECT id, name, description
         FROM extracurriculars
         WHERE deleted_at IS NULL
         ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| RawActiveExtracurricular {
            id: row.id,
            name: row.name,
            description: row.description,
        })
        .collect())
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
    cs_by_curriculum: &HashMap<Uuid, Vec<RawCurriculumSubject>>,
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
                curriculum_subjects: cs_by_curriculum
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

    let (active_curricula, grade_rows, active_subjects, classrooms) = tokio::try_join!(
        fetch_active_curricula(pool, year.id),
        fetch_grade_year_rows(pool, year.id),
        fetch_active_subjects(pool),
        fetch_active_classrooms(pool, year.id),
    )?;
    let grade_ids: Vec<Uuid> = grade_rows.iter().map(|row| row.grade_id).collect();
    let curriculum_ids: Vec<Uuid> = grade_rows
        .iter()
        .filter(|row| row.curriculum_is_active && !row.curriculum_deleted)
        .map(|row| row.curriculum_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (grade_subject_layouts, cs_by_curriculum) = tokio::try_join!(
        fetch_grade_subject_layouts(pool, &grade_ids),
        fetch_curriculum_subjects_map(pool, &curriculum_ids),
    )?;
    let grade_academic_years = assemble_grade_years(grade_rows, &cs_by_curriculum);

    Ok(RawAcademicPublicSummary {
        academic_year: Some(RawActiveAcademicYear { name: year.name }),
        active_curricula,
        grade_academic_years,
        grade_subject_layouts,
        active_subjects,
        classrooms,
        extracurriculars,
    })
}
