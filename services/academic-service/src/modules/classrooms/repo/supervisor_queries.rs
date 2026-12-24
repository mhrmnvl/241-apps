use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::classrooms::domain::SupervisedClassroomDto;

#[derive(FromRow)]
struct SupervisedClassroomRow {
    id: Uuid,
    code: String,
    name: Option<String>,
    grade_id: Uuid,
    grade_name: Option<String>,
    grade_level: Option<i32>,
}

pub(crate) async fn list_supervised(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<SupervisedClassroomDto>, AppError> {
    let rows: Vec<SupervisedClassroomRow> = sqlx::query_as(
        "SELECT
            c.id, c.code, c.name, c.grade_id,
            g.name AS grade_name, g.level AS grade_level
         FROM classroom_supervisors cs
         JOIN classrooms c ON c.id = cs.classroom_id
         JOIN grades g ON g.id = c.grade_id
         WHERE cs.employee_id = $1
           AND cs.semester_id = $2
           AND cs.deleted_at IS NULL
           AND c.deleted_at IS NULL
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, c.id ASC",
    )
    .bind(employee_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| SupervisedClassroomDto {
            id: row.id,
            code: row.code,
            name: row.name,
            grade_id: row.grade_id,
            grade_name: row.grade_name,
            grade_level: row.grade_level,
        })
        .collect())
}

pub(crate) async fn supervises(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM classroom_supervisors cs
            JOIN classrooms c ON c.id = cs.classroom_id
            WHERE cs.employee_id = $1
              AND cs.classroom_id = $2
              AND cs.semester_id = $3
              AND cs.deleted_at IS NULL
              AND c.deleted_at IS NULL
        )",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
