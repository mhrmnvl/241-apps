use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_active_by_id;
use crate::modules::announcements::domain::AnnouncementRow;

pub(in crate::modules::announcements) async fn create_announcement(
    pool: &PgPool,
    title: &str,
    content: &str,
    wave_id: Option<Uuid>,
    is_published: bool,
    published_at: Option<Timestamp>,
    created_by_id: Uuid,
) -> Result<AnnouncementRow, AppError> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_announcements \
            (id, wave_id, title, content, is_published, published_at, created_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(wave_id)
    .bind(title)
    .bind(content)
    .bind(is_published)
    .bind((published_at).map(jiff_sqlx::Timestamp::from))
    .bind(created_by_id)
    .execute(pool)
    .await?;

    find_active_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("created announcement missing"))
}

pub(in crate::modules::announcements) async fn update_announcement(
    pool: &PgPool,
    id: Uuid,
    title: &str,
    content: &str,
    wave_id: Option<Uuid>,
    is_published: bool,
    published_at: Option<Timestamp>,
) -> Result<AnnouncementRow, AppError> {
    sqlx::query(
        "UPDATE admission_announcements \
         SET title = $2, content = $3, wave_id = $4, is_published = $5, published_at = $6, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(title)
    .bind(content)
    .bind(wave_id)
    .bind(is_published)
    .bind((published_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;

    find_active_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengumuman tidak ditemukan"))
}

pub(in crate::modules::announcements) async fn publish_announcement_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<AnnouncementRow, AppError> {
    let res = sqlx::query(
        "UPDATE admission_announcements \
         SET is_published = true, published_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut **tx)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Pengumuman tidak ditemukan"));
    }

    find_active_by_id(&mut **tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengumuman tidak ditemukan"))
}

#[cfg(test)]
pub(in crate::modules::announcements) async fn publish_announcement(
    pool: &PgPool,
    id: Uuid,
) -> Result<AnnouncementRow, AppError> {
    let mut tx = pool.begin().await?;
    let updated = publish_announcement_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(in crate::modules::announcements) async fn soft_delete_announcement(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_announcements \
         SET deleted_at = NOW(), is_published = false, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Announcement not found"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::announcements::repo::reader::find_published_for_user;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn filters_published_by_wave_and_hides_soft_deleted(pool: PgPool) -> TestResult {
        let ay_id = Uuid::new_v4();
        let w1 = Uuid::new_v4();
        let w2 = Uuid::new_v4();
        let u1 = Uuid::new_v4();
        let admin = Uuid::new_v4();
        let start = jiff::civil::date(2026, 1, 1);
        let end = jiff::civil::date(2026, 12, 31);

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'G1', 'A1', $3, $4, $5, 10, 0), ($2, 'G2', 'A2', $3, $4, $5, 10, 0)",
        )
        .bind(w1)
        .bind(w2)
        .bind(ay_id)
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, 'A1-0001', 'Santri')",
        )
        .bind(u1)
        .bind(w1)
        .execute(&pool)
        .await?;

        let a1 = create_announcement(&pool, "W1", "Body1", Some(w1), false, None, admin).await?;
        let _a2 = create_announcement(
            &pool,
            "W2",
            "Body2",
            Some(w2),
            true,
            Some(Timestamp::now()),
            admin,
        )
        .await?;
        let _global = create_announcement(
            &pool,
            "All",
            "BodyAll",
            None,
            true,
            Some(Timestamp::now()),
            admin,
        )
        .await?;

        assert_eq!(find_published_for_user(&pool, u1).await?.len(), 1);
        let pub1 = publish_announcement(&pool, a1.id).await?;
        assert!(pub1.is_published);
        assert_eq!(find_published_for_user(&pool, u1).await?.len(), 2);

        soft_delete_announcement(&pool, a1.id).await?;
        assert!(find_active_by_id(&pool, a1.id).await?.is_none());
        assert_eq!(find_published_for_user(&pool, u1).await?.len(), 1);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn publish_and_notify_scope_in_tx_commits_and_rolls_back_atomically(
        pool: PgPool,
    ) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let admin = Uuid::new_v4();
        let start = jiff::civil::date(2026, 1, 1);
        let end = jiff::civil::date(2026, 12, 31);

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'G1', 'PUB1', $2, $3, $4, 10, 0)",
        )
        .bind(wave_id)
        .bind(ay_id)
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, $3, 'PUB1-0001', 'Santri')",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .execute(&pool)
        .await?;

        let draft = create_announcement(
            &pool,
            "Info Gel 1",
            "Isi Pengumuman",
            Some(wave_id),
            false,
            None,
            admin,
        )
        .await?;

        let mut rolled_back_tx = pool.begin().await?;
        let _ = publish_announcement_in_tx(&mut rolled_back_tx, draft.id).await?;
        let sent = crate::modules::notifications::notify_scope_in_tx(
            &mut rolled_back_tx,
            Some(wave_id),
            "Info Gel 1",
            "Isi Pengumuman",
        )
        .await?;
        assert_eq!(sent, 1);
        rolled_back_tx.rollback().await?;

        let still_unpublished = find_active_by_id(&pool, draft.id).await?.ok_or("missing")?;
        assert!(!still_unpublished.is_published);
        let notif_count_before: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM admission_notifications WHERE application_id = $1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        assert_eq!(notif_count_before, 0);

        let mut committed_tx = pool.begin().await?;
        let published = publish_announcement_in_tx(&mut committed_tx, draft.id).await?;
        assert!(published.is_published);
        crate::modules::notifications::notify_scope_in_tx(
            &mut committed_tx,
            published.wave_id,
            &published.title,
            &published.content,
        )
        .await?;
        committed_tx.commit().await?;

        let notif_count_after: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM admission_notifications WHERE application_id = $1 AND type = 'ANNOUNCEMENT'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        assert_eq!(notif_count_after, 1);
        Ok(())
    }
}
