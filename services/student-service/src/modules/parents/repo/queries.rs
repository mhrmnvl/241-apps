use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{ParentRow, ParentStudentRow};
use crate::modules::parents::domain::ListParentsFilter;

const LIST_PARENTS_SQL: &str = "SELECT p.id, p.name, p.nik, p.birth_place, p.birth_date, \
    p.email, p.phone, p.occupation_id, p.education_id, p.income, \
    (SELECT COUNT(*)::bigint \
     FROM student_parents sp \
     JOIN students s ON s.id = sp.student_id \
     WHERE sp.parent_id = p.id \
       AND sp.deleted_at IS NULL \
       AND s.deleted_at IS NULL) AS student_parents_count \
    FROM parents p \
    WHERE p.deleted_at IS NULL \
      AND ($1::uuid IS NULL OR p.occupation_id = $1) \
      AND ($2::text IS NULL OR ( \
          p.name ILIKE $2 ESCAPE '\\' \
          OR p.nik ILIKE $2 ESCAPE '\\' \
          OR p.email ILIKE $2 ESCAPE '\\' \
          OR p.phone ILIKE $2 ESCAPE '\\' \
      )) \
    ORDER BY p.name ASC, p.id ASC \
    LIMIT $3 OFFSET $4";

const COUNT_PARENTS_SQL: &str = "SELECT COUNT(*) \
    FROM parents p \
    WHERE p.deleted_at IS NULL \
      AND ($1::uuid IS NULL OR p.occupation_id = $1) \
      AND ($2::text IS NULL OR ( \
          p.name ILIKE $2 ESCAPE '\\' \
          OR p.nik ILIKE $2 ESCAPE '\\' \
          OR p.email ILIKE $2 ESCAPE '\\' \
          OR p.phone ILIKE $2 ESCAPE '\\' \
      ))";

pub(crate) async fn list(
    pool: &PgPool,
    filter: &ListParentsFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ParentRow>, i64), AppError> {
    let search_pattern = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(escape_like_pattern);

    let rows = sqlx::query_as::<_, ParentRow>(LIST_PARENTS_SQL)
        .bind(filter.occupation_id)
        .bind(&search_pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    let total: i64 = sqlx::query_scalar(COUNT_PARENTS_SQL)
        .bind(filter.occupation_id)
        .bind(&search_pattern)
        .fetch_one(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ParentRow>, AppError> {
    let row = sqlx::query_as::<_, ParentRow>(
        "SELECT p.id, p.name, p.nik, p.birth_place, p.birth_date, p.email, p.phone, \
                p.occupation_id, p.education_id, p.income, \
                (SELECT COUNT(*)::bigint \
                 FROM student_parents sp \
                 JOIN students s ON s.id = sp.student_id \
                 WHERE sp.parent_id = p.id \
                   AND sp.deleted_at IS NULL \
                   AND s.deleted_at IS NULL) AS student_parents_count \
         FROM parents p \
         WHERE p.id = $1 AND p.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn list_student_links(
    pool: &PgPool,
    parent_id: Uuid,
) -> Result<Vec<ParentStudentRow>, AppError> {
    let rows = sqlx::query_as::<_, ParentStudentRow>(
        "SELECT sp.student_id, sp.is_primary \
         FROM student_parents sp \
         JOIN students s ON s.id = sp.student_id \
         WHERE sp.parent_id = $1 \
           AND sp.deleted_at IS NULL \
           AND s.deleted_at IS NULL \
         ORDER BY sp.is_primary DESC, sp.student_id ASC",
    )
    .bind(parent_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn exists_by_nik(
    pool: &PgPool,
    nik: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
           SELECT 1 FROM parents \
           WHERE nik = $1 AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2) \
         )",
    )
    .bind(nik)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn count_by_occupation(
    pool: &PgPool,
    occupation_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint \
         FROM parents \
         WHERE occupation_id = $1 AND deleted_at IS NULL",
    )
    .bind(occupation_id)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

fn escape_like_pattern(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len() + 2);
    escaped.push('%');
    for ch in raw.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    escaped
}
