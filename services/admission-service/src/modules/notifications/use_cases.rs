use chrono::Utc;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{NotificationDto, NotificationListMeta, NotificationsReadDto};
use super::repo;
use crate::shared::enums::AdmissionNotificationType;
use crate::shared::response::QueueResponse;

pub async fn notify(
    pool: &PgPool,
    application_id: Uuid,
    kind: AdmissionNotificationType,
    title: &str,
    message: &str,
) -> Result<(), AppError> {
    repo::create_notification(pool, application_id, kind, title, message).await?;
    Ok(())
}

pub async fn notify_best_effort(
    pool: &PgPool,
    application_id: Uuid,
    kind: AdmissionNotificationType,
    title: &str,
    message: &str,
) {
    if let Err(err) = notify(pool, application_id, kind, title, message).await {
        tracing::warn!(
            application_id = %application_id,
            kind = kind.as_str(),
            error = %err,
            "best-effort admission notification failed"
        );
    }
}

pub async fn notify_scope(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    title: &str,
    message: &str,
) -> Result<u64, AppError> {
    repo::create_for_scope(pool, wave_id, title, message).await
}

pub async fn notify_scope_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    wave_id: Option<Uuid>,
    title: &str,
    message: &str,
) -> Result<u64, AppError> {
    repo::create_for_scope(&mut **tx, wave_id, title, message).await
}

pub(super) async fn get_my_notifications(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<QueueResponse<NotificationDto, NotificationListMeta>, AppError> {
    let application_id = repo::find_application_id_by_user(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    let (rows, unread_count) = repo::find_notifications(pool, application_id).await?;
    let items = rows.into_iter().map(NotificationDto::from).collect();
    Ok(QueueResponse::new(
        items,
        NotificationListMeta { unread_count },
    ))
}

pub(super) async fn mark_one_read(
    pool: &PgPool,
    user_id: Uuid,
    notification_id: Uuid,
) -> Result<NotificationDto, AppError> {
    let existing = repo::find_my_notification(pool, user_id, notification_id)
        .await?
        .ok_or_else(|| AppError::not_found("Notification not found"))?;
    let read_at = existing.read_at.unwrap_or_else(Utc::now);
    let updated = repo::mark_notification_read(pool, existing.id, read_at).await?;
    Ok(NotificationDto::from(updated))
}

pub(super) async fn mark_all_read(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<NotificationsReadDto, AppError> {
    let updated = repo::mark_all_notifications_read(pool, user_id).await?;
    Ok(NotificationsReadDto {
        success: true,
        updated_count: i64::try_from(updated).unwrap_or(i64::MAX),
    })
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    #[sqlx::test(migrations = "./migrations")]
    async fn notify_best_effort_swallows_db_errors_without_propagating(pool: PgPool) {
        let missing_app_id = Uuid::new_v4();
        notify_best_effort(
            &pool,
            missing_app_id,
            AdmissionNotificationType::StatusChange,
            "Judul",
            "Isi pesan",
        )
        .await;
    }
}
