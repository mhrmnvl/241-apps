use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::SubjectRow;
use crate::modules::subjects::domain::{
    SubjectRecordDto, ValidatedCreateSubject, ValidatedUpdateSubject,
};
use crate::shared::subject_order::{lock_subject_order_tx, next_place_tx};

async fn assert_group_exists_tx(
    tx: &mut Transaction<'_, Postgres>,
    group_id: Option<Uuid>,
) -> Result<(), AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT $1::uuid IS NULL
             OR EXISTS(SELECT 1 FROM subject_groups WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(group_id)
    .fetch_one(&mut **tx)
    .await?;
    if exists {
        Ok(())
    } else {
        Err(AppError::bad_request("SUBJECT_GROUP_NOT_FOUND"))
    }
}

pub(crate) async fn insert(
    pool: &PgPool,
    input: &ValidatedCreateSubject,
) -> Result<SubjectRecordDto, AppError> {
    let mut tx = pool.begin().await?;
    lock_subject_order_tx(&mut tx).await?;
    assert_group_exists_tx(&mut tx, input.group_id).await?;
    let place = next_place_tx(&mut tx, input.group_id).await?;
    let row: SubjectRow = sqlx::query_as(
        "INSERT INTO subjects (name, code, group_id, sort_order) VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, group_id, sort_order",
    )
    .bind(&input.name)
    .bind(&input.code)
    .bind(input.group_id)
    .bind(place)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row.into_record())
}

async fn move_to_group_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    group_id: Option<Uuid>,
) -> Result<(), AppError> {
    lock_subject_order_tx(tx).await?;
    assert_group_exists_tx(tx, group_id).await?;
    let place = next_place_tx(tx, group_id).await?;
    sqlx::query(
        "UPDATE subjects SET group_id = $2, sort_order = $3
         WHERE id = $1 AND deleted_at IS NULL AND group_id IS DISTINCT FROM $2",
    )
    .bind(id)
    .bind(group_id)
    .bind(place)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateSubject,
) -> Result<SubjectRecordDto, AppError> {
    let mut tx = pool.begin().await?;
    if input.group_id.is_changed() {
        move_to_group_tx(&mut tx, id, input.group_id.value().copied()).await?;
    }
    let row: Option<SubjectRow> = sqlx::query_as(
        "UPDATE subjects SET name = COALESCE($2, name),
            code = CASE WHEN $3 THEN $4 ELSE code END
         WHERE id = $1 AND deleted_at IS NULL RETURNING id, code, name, group_id, sort_order",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.code.is_changed())
    .bind(input.code.value().map(String::as_str))
    .fetch_optional(&mut *tx)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("SUBJECT_NOT_FOUND"))?;
    tx.commit().await?;
    Ok(row.into_record())
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM subjects WHERE id=$1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("SUBJECT_NOT_FOUND"))?;
    let dependent: Option<String> = sqlx::query_scalar(
        "SELECT CASE
            WHEN EXISTS (SELECT 1 FROM teaching_assignments WHERE subject_id=$1 AND deleted_at IS NULL) THEN 'TEACHING_ASSIGNMENTS'
            WHEN EXISTS (SELECT 1 FROM curriculum_subjects WHERE subject_id=$1 AND deleted_at IS NULL) THEN 'CURRICULUM_SUBJECTS'
            WHEN EXISTS (SELECT 1 FROM grade_subject_layouts WHERE subject_id=$1) THEN 'GRADE_SUBJECT_LAYOUTS'
         END",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(reason) = dependent {
        return Err(AppError::conflict("SUBJECT_NOT_DELETABLE").with("dependent", &reason));
    }
    sqlx::query("UPDATE subjects SET deleted_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn save_subject_places_tx(
    tx: &mut Transaction<'_, Postgres>,
    places: &[(Uuid, i32)],
) -> Result<(), AppError> {
    let (ids, orders): (Vec<Uuid>, Vec<i32>) = places.iter().copied().unzip();
    sqlx::query(
        "UPDATE subjects SET sort_order = t.place
         FROM UNNEST($1::uuid[], $2::int4[]) AS t(id, place) WHERE subjects.id = t.id",
    )
    .bind(&ids)
    .bind(&orders)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
