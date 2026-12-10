use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::reader::find_active_by_id;
use crate::modules::announcements::domain::AnnouncementRow;

pub(in crate::modules::announcements) async fn create_announcement(
    pool: &PgPool,
    title: &str,
    content: &str,
    wave_id: Option<Uuid>,
    is_published: bool,
    published_at: Option<DateTime<Utc>>,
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
    .bind(published_at)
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
    published_at: Option<DateTime<Utc>>,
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
    .bind(published_at)
    .execute(pool)
    .await?;

    find_active_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Announcement not found"))
}

pub(in crate::modules::announcements) async fn publish_announcement(
    pool: &PgPool,
    id: Uuid,
) -> Result<AnnouncementRow, AppError> {
    sqlx::query(
        "UPDATE admission_announcements \
         SET is_published = true, published_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;

    find_active_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Announcement not found"))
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
    use chrono::NaiveDate;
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
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("d")?;
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("d")?;

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'G1', 'A1', $3, $4, $5, 10, 0), ($2, 'G2', 'A2', $3, $4, $5, 10, 0)",
        )
        .bind(w1)
        .bind(w2)
        .bind(ay_id)
        .bind(start)
        .bind(end)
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
            Some(Utc::now()),
            admin,
        )
        .await?;
        let _global =
            create_announcement(&pool, "All", "BodyAll", None, true, Some(Utc::now()), admin)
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
}
