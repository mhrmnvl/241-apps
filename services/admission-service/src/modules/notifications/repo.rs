use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::NotificationRow;
use crate::shared::enums::AdmissionNotificationType;

const SELECT_COLS: &str = "id, application_id, type, title, message, read_at, created_at";

#[derive(Debug, FromRow)]
struct NotificationDbRow {
    id: Uuid,
    application_id: Uuid,
    #[sqlx(rename = "type")]
    kind: String,
    title: String,
    message: String,
    read_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
}

impl TryFrom<NotificationDbRow> for NotificationRow {
    type Error = AppError;

    fn try_from(row: NotificationDbRow) -> Result<Self, Self::Error> {
        let kind = row
            .kind
            .parse::<AdmissionNotificationType>()
            .map_err(|err| AppError::internal(err.to_string()))?;
        Ok(Self {
            id: row.id,
            application_id: row.application_id,
            kind,
            title: row.title,
            message: row.message,
            read_at: row.read_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: row.created_at.to_jiff(),
        })
    }
}

async fn insert_notification<'e, E>(
    executor: E,
    application_id: Uuid,
    kind: AdmissionNotificationType,
    title: &str,
    message: &str,
) -> Result<NotificationRow, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "INSERT INTO admission_notifications (id, application_id, type, title, message) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING {SELECT_COLS}"
    );
    let row: NotificationDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(application_id)
        .bind(kind.as_str())
        .bind(title)
        .bind(message)
        .fetch_one(executor)
        .await?;
    NotificationRow::try_from(row)
}

pub(crate) async fn create_notification_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    kind: AdmissionNotificationType,
    title: &str,
    message: &str,
) -> Result<NotificationRow, AppError> {
    insert_notification(&mut **tx, application_id, kind, title, message).await
}

pub(super) async fn create_notification(
    pool: &PgPool,
    application_id: Uuid,
    kind: AdmissionNotificationType,
    title: &str,
    message: &str,
) -> Result<NotificationRow, AppError> {
    insert_notification(pool, application_id, kind, title, message).await
}

pub(super) async fn create_for_scope<'e, E>(
    executor: E,
    wave_id: Option<Uuid>,
    title: &str,
    message: &str,
) -> Result<u64, AppError>
where
    E: PgExecutor<'e>,
{
    let result = sqlx::query(
        "INSERT INTO admission_notifications (application_id, type, title, message) \
         SELECT id, 'ANNOUNCEMENT', $2, $3 \
         FROM admission_applications \
         WHERE deleted_at IS NULL AND ($1::uuid IS NULL OR wave_id = $1)",
    )
    .bind(wave_id)
    .bind(title)
    .bind(message)
    .execute(executor)
    .await?;
    Ok(result.rows_affected())
}

pub(super) async fn find_application_id_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(super) async fn find_notifications(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<(Vec<NotificationRow>, i64), AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM admission_notifications \
         WHERE application_id = $1 \
         ORDER BY created_at DESC, id ASC \
         LIMIT 50"
    );
    let rows: Vec<NotificationDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(application_id)
        .fetch_all(pool)
        .await?;
    let unread_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM admission_notifications \
         WHERE application_id = $1 AND read_at IS NULL",
    )
    .bind(application_id)
    .fetch_one(pool)
    .await?;
    let items = rows
        .into_iter()
        .map(NotificationRow::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, unread_count))
}

pub(super) async fn find_my_notification(
    pool: &PgPool,
    user_id: Uuid,
    notification_id: Uuid,
) -> Result<Option<NotificationRow>, AppError> {
    let sql = "SELECT n.id, n.application_id, n.type, n.title, n.message, n.read_at, n.created_at \
         FROM admission_notifications n \
         JOIN admission_applications a ON a.id = n.application_id \
         WHERE n.id = $1 AND a.user_id = $2 AND a.deleted_at IS NULL";
    let row: Option<NotificationDbRow> = sqlx::query_as(sql)
        .bind(notification_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    row.map(NotificationRow::try_from).transpose()
}

pub(super) async fn mark_notification_read(
    pool: &PgPool,
    notification_id: Uuid,
    read_at: Timestamp,
) -> Result<NotificationRow, AppError> {
    let sql = format!(
        "UPDATE admission_notifications \
         SET read_at = COALESCE(read_at, $2) \
         WHERE id = $1 \
         RETURNING {SELECT_COLS}"
    );
    let row: NotificationDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(notification_id)
        .bind(jiff_sqlx::Timestamp::from(read_at))
        .fetch_one(pool)
        .await?;
    NotificationRow::try_from(row)
}

pub(super) async fn mark_all_notifications_read(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<u64, AppError> {
    let result = sqlx::query(
        "UPDATE admission_notifications n \
         SET read_at = now() \
         FROM admission_applications a \
         WHERE n.application_id = a.id \
           AND a.user_id = $1 \
           AND a.deleted_at IS NULL \
           AND n.read_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

#[cfg(test)]
mod tests {

    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn lists_latest_50_with_unread_count_and_creates_for_scope(pool: PgPool) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave1 = Uuid::new_v4();
        let wave2 = Uuid::new_v4();
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let app1 = Uuid::new_v4();
        let app2 = Uuid::new_v4();
        let start = jiff::civil::date(2026, 1, 1);
        let end = jiff::civil::date(2026, 12, 31);

        for (wid, code) in [(wave1, "NR1"), (wave2, "NR2")] {
            sqlx::query(
                "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
                 VALUES ($1, $2, $2, $3, $4, $5, 10, 100000)",
            )
            .bind(wid)
            .bind(code)
            .bind(ay_id)
            .bind(jiff_sqlx::Date::from(start))
            .bind(jiff_sqlx::Date::from(end))
            .execute(&pool)
            .await?;
        }
        for (aid, uid, wid, reg) in [(app1, u1, wave1, "NR1-0001"), (app2, u2, wave2, "NR2-0001")] {
            sqlx::query(
                "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name) \
                 VALUES ($1, $2, $3, $4, 'Siswa')",
            )
            .bind(aid)
            .bind(uid)
            .bind(wid)
            .bind(reg)
            .execute(&pool)
            .await?;
        }

        for idx in 0..55 {
            create_notification(
                &pool,
                app1,
                AdmissionNotificationType::General,
                &format!("Title {idx}"),
                "Body",
            )
            .await?;
        }
        let (rows, unread) = find_notifications(&pool, app1).await?;
        assert_eq!(rows.len(), 50);
        assert_eq!(unread, 55);

        let inserted_scoped =
            create_for_scope(&pool, Some(wave2), "Gel 2", "Pengumuman Gel 2").await?;
        assert_eq!(inserted_scoped, 1);

        let inserted_global = create_for_scope(&pool, None, "Semua", "Pengumuman Umum").await?;
        assert_eq!(inserted_global, 2);

        let updated = mark_all_notifications_read(&pool, u1).await?;
        assert_eq!(updated, 56);
        let (_, unread_after) = find_notifications(&pool, app1).await?;
        assert_eq!(unread_after, 0);
        Ok(())
    }
}
