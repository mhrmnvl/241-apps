use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

const SUBJECT_ORDER_LOCK_KEY: &str = "academic_subject_order";

#[derive(Debug, Clone, FromRow)]
pub(crate) struct SubjectPlaceRow {
    pub subject_id: Uuid,
    pub code: Option<String>,
    pub name: String,
    pub group_name: Option<String>,
    pub position: i32,
    pub is_deleted: bool,
}

pub(crate) async fn list_subject_places(pool: &PgPool) -> Result<Vec<SubjectPlaceRow>, AppError> {
    let rows = sqlx::query_as(
        "SELECT s.id AS subject_id, s.code, s.name, g.name AS group_name,
                (ROW_NUMBER() OVER (
                    ORDER BY COALESCE(g.sort_order, s.sort_order), g.id NULLS FIRST,
                             s.sort_order, LOWER(s.name), s.id
                ))::integer AS position,
                (s.deleted_at IS NOT NULL) AS is_deleted
         FROM subjects s
         LEFT JOIN subject_groups g ON g.id = s.group_id
         ORDER BY position",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn lock_subject_order_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(SUBJECT_ORDER_LOCK_KEY)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn next_place_tx(
    tx: &mut Transaction<'_, Postgres>,
    group_id: Option<Uuid>,
) -> Result<i32, AppError> {
    let last: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(place), 0) FROM (
             SELECT sort_order AS place FROM subjects WHERE group_id IS NOT DISTINCT FROM $1
             UNION ALL
             SELECT sort_order FROM subject_groups WHERE $1::uuid IS NULL
         ) places",
    )
    .bind(group_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(last.saturating_add(1))
}
