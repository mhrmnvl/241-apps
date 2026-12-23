use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{BiodataStudentRow, BiodataWithParents};
use crate::modules::students::domain::biodata::RawBiodataParent;

#[derive(FromRow)]
struct BiodataParentLinkRow {
    student_id: Uuid,
    relation: String,
    is_primary: bool,
    name: String,
    phone: Option<String>,
    occupation_id: Uuid,
}

pub(crate) async fn list_biodata_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<BiodataWithParents>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let students = sqlx::query_as::<_, BiodataStudentRow>(
        "SELECT id, user_id, child_order, family_status, previous_school_name, \
                admitted_at, admitted_grade_id \
         FROM students WHERE id = ANY($1) AND deleted_at IS NULL ORDER BY id",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    if students.is_empty() {
        return Ok(Vec::new());
    }
    let student_ids: Vec<Uuid> = students.iter().map(|s| s.id).collect();
    let links = sqlx::query_as::<_, BiodataParentLinkRow>(
        "SELECT sp.student_id, sp.relation, sp.is_primary, p.name, p.phone, p.occupation_id \
         FROM student_parents sp \
         JOIN parents p ON p.id = sp.parent_id \
         WHERE sp.student_id = ANY($1) \
           AND sp.deleted_at IS NULL \
           AND p.deleted_at IS NULL \
         ORDER BY sp.student_id ASC, sp.is_primary DESC, sp.id ASC",
    )
    .bind(&student_ids)
    .fetch_all(pool)
    .await?;

    let mut by_student: HashMap<Uuid, Vec<RawBiodataParent>> = HashMap::new();
    for link in links {
        by_student
            .entry(link.student_id)
            .or_default()
            .push(RawBiodataParent {
                relation: link.relation,
                is_primary: link.is_primary,
                name: link.name,
                phone: link.phone,
                occupation_id: link.occupation_id,
            });
    }
    Ok(students
        .into_iter()
        .map(|student| {
            let parents = by_student.remove(&student.id).unwrap_or_default();
            BiodataWithParents { student, parents }
        })
        .collect())
}
