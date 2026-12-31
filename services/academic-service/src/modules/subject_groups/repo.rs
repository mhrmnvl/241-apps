use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::SubjectGroupDto;

#[derive(FromRow)]
struct SubjectGroupRow {
    id: Uuid,
    name: String,
    sort_order: i32,
}

impl From<SubjectGroupRow> for SubjectGroupDto {
    fn from(row: SubjectGroupRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            sort_order: row.sort_order,
        }
    }
}

pub(super) async fn list(pool: &PgPool) -> Result<Vec<SubjectGroupDto>, AppError> {
    let rows: Vec<SubjectGroupRow> = sqlx::query_as(
        "SELECT id, name, sort_order FROM subject_groups
         WHERE deleted_at IS NULL ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(SubjectGroupDto::from).collect())
}

pub(super) async fn has_duplicate_name_tx(
    tx: &mut Transaction<'_, Postgres>,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subject_groups WHERE LOWER(name) = LOWER($1)
         AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2))",
    )
    .bind(name)
    .bind(exclude_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(super) async fn insert_tx(
    tx: &mut Transaction<'_, Postgres>,
    name: &str,
    sort_order: i32,
) -> Result<SubjectGroupDto, AppError> {
    let row: SubjectGroupRow = sqlx::query_as(
        "INSERT INTO subject_groups (name, sort_order) VALUES ($1, $2)
         RETURNING id, name, sort_order",
    )
    .bind(name)
    .bind(sort_order)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.into())
}

pub(super) async fn rename_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    name: &str,
) -> Result<SubjectGroupDto, AppError> {
    let row: Option<SubjectGroupRow> = sqlx::query_as(
        "UPDATE subject_groups SET name = $2 WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, sort_order",
    )
    .bind(id)
    .bind(name)
    .fetch_optional(&mut **tx)
    .await?;
    row.map(SubjectGroupDto::from)
        .ok_or_else(|| AppError::not_found("SUBJECT_GROUP_NOT_FOUND"))
}

pub(super) async fn has_subjects_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let exists = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE group_id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(super) async fn soft_delete_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE subject_groups SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    deleted
        .map(|_| ())
        .ok_or_else(|| AppError::not_found("SUBJECT_GROUP_NOT_FOUND"))
}

pub(super) async fn load_group_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<HashSet<Uuid>, AppError> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM subject_groups WHERE deleted_at IS NULL")
            .fetch_all(&mut **tx)
            .await?;
    Ok(ids.into_iter().collect())
}

pub(super) async fn load_group_of_subjects_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<HashMap<Uuid, Option<Uuid>>, AppError> {
    let rows: Vec<(Uuid, Option<Uuid>)> =
        sqlx::query_as("SELECT id, group_id FROM subjects WHERE deleted_at IS NULL")
            .fetch_all(&mut **tx)
            .await?;
    Ok(rows.into_iter().collect())
}

pub(super) async fn save_group_places_tx(
    tx: &mut Transaction<'_, Postgres>,
    places: &[(Uuid, i32)],
) -> Result<(), AppError> {
    let (ids, orders): (Vec<Uuid>, Vec<i32>) = places.iter().copied().unzip();
    sqlx::query(
        "UPDATE subject_groups SET sort_order = t.place
         FROM UNNEST($1::uuid[], $2::int4[]) AS t(id, place) WHERE subject_groups.id = t.id",
    )
    .bind(&ids)
    .bind(&orders)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
