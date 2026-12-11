use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::activities::domain::{
    ActivityCategory, ActivityStatus, UpdateActivityInput, resolve_activity_dates,
};
use crate::modules::activities::repo::activities::find_by_id;
use crate::modules::activities::repo::{ActivityPicPatch, ActivityRecord, NewActivity};

pub(in crate::modules::activities) async fn insert_activity(
    pool: &PgPool,
    row: &NewActivity<'_>,
) -> Result<ActivityRecord, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_activities
            (title, category, semester_id, academic_year_label, start_date, end_date,
             location, pic_user_id, pic_name_snapshot, participant_count, status,
             summary, created_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING id",
    )
    .bind(row.title)
    .bind(row.category.as_db())
    .bind(row.semester_id)
    .bind(row.academic_year_label)
    .bind(jiff_sqlx::Date::from(row.start_date))
    .bind(jiff_sqlx::Date::from(row.end_date))
    .bind(row.location)
    .bind(row.pic_user_id)
    .bind(row.pic_name_snapshot)
    .bind(row.participant_count)
    .bind(row.status.as_db())
    .bind(row.summary)
    .bind(row.created_by_user_id)
    .fetch_one(pool)
    .await?;
    find_by_id(pool, id).await
}

async fn apply_activity_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    actor_uuid: Uuid,
    input: &UpdateActivityInput,
    pic_patch: &ActivityPicPatch,
    start_date: Date,
    end_date: Date,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE student_activities
         SET title = COALESCE($2, title),
             category = COALESCE($3, category),
             semester_id = CASE WHEN $4 THEN $5 ELSE semester_id END,
             academic_year_label = CASE WHEN $6 THEN $7 ELSE academic_year_label END,
             start_date = $8, end_date = $9,
             location = CASE WHEN $10 THEN $11 ELSE location END,
             pic_user_id = CASE WHEN $12 THEN $13 ELSE pic_user_id END,
             pic_name_snapshot = CASE WHEN $14 THEN $15 ELSE pic_name_snapshot END,
             participant_count = CASE WHEN $16 THEN $17 ELSE participant_count END,
             status = COALESCE($18, status),
             summary = CASE WHEN $19 THEN $20 ELSE summary END,
             updated_by_user_id = $21, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(&input.title)
    .bind(input.category.map(ActivityCategory::as_db))
    .bind(input.semester_id.is_changed())
    .bind(input.semester_id.value().copied())
    .bind(input.academic_year_label.is_changed())
    .bind(input.academic_year_label.value())
    .bind(jiff_sqlx::Date::from(start_date))
    .bind(jiff_sqlx::Date::from(end_date))
    .bind(input.location.is_changed())
    .bind(input.location.value())
    .bind(pic_patch.pic_user_id.is_changed())
    .bind(pic_patch.pic_user_id.value().copied())
    .bind(pic_patch.pic_name_snapshot.is_changed())
    .bind(pic_patch.pic_name_snapshot.value())
    .bind(input.participant_count.is_changed())
    .bind(input.participant_count.value().copied())
    .bind(input.status.map(ActivityStatus::as_db))
    .bind(input.summary.is_changed())
    .bind(input.summary.value())
    .bind(actor_uuid)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::activities) async fn update_activity(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    input: &UpdateActivityInput,
    pic_patch: &ActivityPicPatch,
) -> Result<ActivityRecord, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<(jiff_sqlx::Date, jiff_sqlx::Date)> = sqlx::query_as(
        "SELECT start_date, end_date FROM student_activities WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let (cur_start, cur_end) =
        current.ok_or_else(|| AppError::not_found("Kegiatan kesantrian tidak ditemukan"))?;
    let (start_date, end_date) = resolve_activity_dates(
        cur_start.to_jiff(),
        cur_end.to_jiff(),
        input.start_date,
        input.end_date,
    )?;
    apply_activity_update(
        &mut tx, id, actor_uuid, input, pic_patch, start_date, end_date,
    )
    .await?;
    tx.commit().await?;
    find_by_id(pool, id).await
}

pub(in crate::modules::activities) async fn soft_delete_activity(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let mut tx = pool.begin().await?;
    let deleted_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_activities
         SET deleted_at = now(), updated_by_user_id = $2, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(actor_uuid)
    .fetch_optional(&mut *tx)
    .await?;
    if deleted_id.is_none() {
        return Err(AppError::not_found("Kegiatan kesantrian tidak ditemukan"));
    }
    let att_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT attachment_id FROM activity_documents WHERE activity_id = $1")
            .bind(id)
            .fetch_all(&mut *tx)
            .await?;
    tx.commit().await?;
    Ok(att_ids)
}
