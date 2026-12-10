use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::dtos::{RawActiveSubject, RawCurriculumSubject, RawGradeSubjectLayout};

#[derive(FromRow)]
pub(super) struct GradeYearRow {
    pub grade_id: Uuid,
    pub grade_name: String,
    pub grade_level: i32,
    pub curriculum_id: Uuid,
    pub curriculum_name: String,
    pub curriculum_is_active: bool,
    pub curriculum_deleted: bool,
}

#[derive(FromRow)]
struct CurriculumSubjectRow {
    curriculum_id: Uuid,
    subject_id: Uuid,
    subject_code: Option<String>,
    subject_name: String,
}

#[derive(FromRow)]
struct SubjectRow {
    id: Uuid,
    code: Option<String>,
    name: String,
}

#[derive(FromRow)]
struct LayoutRow {
    grade_id: Uuid,
    subject_id: Uuid,
    parent_label: Option<String>,
    sort_order: i32,
}

pub(super) async fn fetch_grade_year_rows(
    pool: &PgPool,
    year_id: Uuid,
) -> Result<Vec<GradeYearRow>, AppError> {
    let rows = sqlx::query_as(
        "SELECT g.id AS grade_id, g.name AS grade_name, g.level AS grade_level,
                c.id AS curriculum_id, c.name AS curriculum_name,
                c.is_active AS curriculum_is_active,
                (c.deleted_at IS NOT NULL) AS curriculum_deleted
         FROM grade_academic_years gay
         INNER JOIN grades g ON g.id = gay.grade_id
         INNER JOIN curricula c ON c.id = gay.curriculum_id
         WHERE gay.academic_year_id = $1
           AND g.is_active = true
           AND g.deleted_at IS NULL
         ORDER BY g.level ASC",
    )
    .bind(year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(super) async fn fetch_curriculum_subjects_map(
    pool: &PgPool,
    curriculum_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<RawCurriculumSubject>>, AppError> {
    if curriculum_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<CurriculumSubjectRow> = sqlx::query_as(
        "SELECT cs.curriculum_id, s.id AS subject_id,
                s.code AS subject_code, s.name AS subject_name
         FROM curriculum_subjects cs
         INNER JOIN subjects s ON s.id = cs.subject_id
         WHERE cs.curriculum_id = ANY($1)
           AND cs.deleted_at IS NULL
           AND s.deleted_at IS NULL
         ORDER BY s.name ASC",
    )
    .bind(curriculum_ids)
    .fetch_all(pool)
    .await?;
    let mut by_curriculum: HashMap<Uuid, Vec<RawCurriculumSubject>> = HashMap::new();
    for row in rows {
        by_curriculum
            .entry(row.curriculum_id)
            .or_default()
            .push(RawCurriculumSubject {
                subject_id: row.subject_id,
                is_deleted: false,
                subject: RawActiveSubject {
                    id: row.subject_id,
                    code: row.subject_code,
                    name: row.subject_name,
                    is_deleted: false,
                },
            });
    }
    Ok(by_curriculum)
}

pub(super) async fn fetch_active_subjects(
    pool: &PgPool,
) -> Result<Vec<RawActiveSubject>, AppError> {
    let rows: Vec<SubjectRow> = sqlx::query_as(
        "SELECT id, code, name FROM subjects WHERE deleted_at IS NULL ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| RawActiveSubject {
            id: row.id,
            code: row.code,
            name: row.name,
            is_deleted: false,
        })
        .collect())
}

pub(super) async fn fetch_grade_subject_layouts(
    pool: &PgPool,
    grade_ids: &[Uuid],
) -> Result<Vec<RawGradeSubjectLayout>, AppError> {
    if grade_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<LayoutRow> = sqlx::query_as(
        "SELECT grade_id, subject_id, parent_label, sort_order
         FROM grade_subject_layouts
         WHERE grade_id = ANY($1)
         ORDER BY grade_id ASC, sort_order ASC",
    )
    .bind(grade_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| RawGradeSubjectLayout {
            grade_id: row.grade_id,
            subject_id: row.subject_id,
            parent_label: row.parent_label,
            sort_order: row.sort_order,
        })
        .collect())
}
