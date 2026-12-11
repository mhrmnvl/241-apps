use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use super::domain::{ListScansFilter, ScanOutcome, ScanReplayRow, ScanWithDeviceRow};

const SCAN_CREDENTIAL_LOCK_NS: i32 = 7_465_002;

const LIST_WHERE: &str = "
    WHERE ($1::uuid IS NULL OR s.device_id = $1)
      AND ($2::uuid IS NULL OR s.credential_id = $2)
      AND ($3::text IS NULL OR s.outcome = $3)
      AND ($4::timestamptz IS NULL OR s.occurred_at >= $4)
      AND ($5::timestamptz IS NULL OR s.occurred_at <= $5)
";

#[derive(FromRow)]
struct ReplayDbRow {
    outcome: String,
    occurred_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct ScanListDbRow {
    id: Uuid,
    device_id: Uuid,
    credential_id: Option<Uuid>,
    presented_code: String,
    client_event_id: Uuid,
    occurred_at: jiff_sqlx::Timestamp,
    received_at: jiff_sqlx::Timestamp,
    outcome: String,
    rejection_reason: Option<String>,
    device_name: String,
}

impl TryFrom<ScanListDbRow> for ScanWithDeviceRow {
    type Error = AppError;

    fn try_from(row: ScanListDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            device_id: row.device_id,
            credential_id: row.credential_id,
            presented_code: row.presented_code,
            client_event_id: row.client_event_id,
            occurred_at: row.occurred_at.to_jiff(),
            received_at: row.received_at.to_jiff(),
            outcome: ScanOutcome::parse_db(&row.outcome)?,
            rejection_reason: row.rejection_reason,
            device_name: row.device_name,
        })
    }
}

pub(super) struct InsertScanParams<'a> {
    pub device_id: Uuid,
    pub credential_id: Option<Uuid>,
    pub presented_code: &'a str,
    pub client_event_id: Uuid,
    pub occurred_at: Timestamp,
    pub outcome: ScanOutcome,
    pub rejection_reason: Option<&'a str>,
}

pub(super) enum InsertScanResult {
    Inserted,
    ConflictUnique,
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505")
    )
}

pub(super) async fn find_by_device_and_event_id(
    pool: &PgPool,
    device_id: Uuid,
    client_event_id: Uuid,
) -> Result<Option<ScanReplayRow>, AppError> {
    let row: Option<ReplayDbRow> = sqlx::query_as(
        "SELECT outcome, occurred_at FROM presence_scans \
         WHERE device_id = $1 AND client_event_id = $2 LIMIT 1",
    )
    .bind(device_id)
    .bind(client_event_id)
    .fetch_optional(pool)
    .await?;
    row.map(|found| {
        Ok(ScanReplayRow {
            outcome: ScanOutcome::parse_db(&found.outcome)?,
            occurred_at: found.occurred_at.to_jiff(),
        })
    })
    .transpose()
}

pub(super) async fn lock_credential_in_tx<'e, E>(
    executor: E,
    credential_id: Uuid,
) -> Result<(), AppError>
where
    E: PgExecutor<'e>,
{
    sqlx::query("SELECT pg_advisory_xact_lock($1::int4, hashtext($2::text))")
        .bind(SCAN_CREDENTIAL_LOCK_NS)
        .bind(credential_id)
        .execute(executor)
        .await?;
    Ok(())
}

pub(super) async fn find_recent_accepted_near<'e, E>(
    executor: E,
    credential_id: Uuid,
    occurred_at: Timestamp,
    window_secs: i64,
) -> Result<Option<Timestamp>, AppError>
where
    E: PgExecutor<'e>,
{
    let window_start = occurred_at - SignedDuration::from_secs(window_secs);
    let window_end = occurred_at + SignedDuration::from_secs(window_secs);
    let recent: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
        "SELECT occurred_at FROM presence_scans \
         WHERE credential_id = $1 AND outcome = 'ACCEPTED' \
           AND occurred_at > $2 AND occurred_at < $3 \
         ORDER BY occurred_at DESC LIMIT 1",
    )
    .bind(credential_id)
    .bind(jiff_sqlx::Timestamp::from(window_start))
    .bind(jiff_sqlx::Timestamp::from(window_end))
    .fetch_optional(executor)
    .await?;
    Ok(recent.map(jiff_sqlx::Timestamp::to_jiff))
}

pub(super) async fn insert_scan_with<'e, E>(
    executor: E,
    params: InsertScanParams<'_>,
) -> Result<InsertScanResult, AppError>
where
    E: PgExecutor<'e>,
{
    let res = sqlx::query(
        "INSERT INTO presence_scans \
         (device_id, credential_id, presented_code, client_event_id, occurred_at, outcome, rejection_reason) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(params.device_id)
    .bind(params.credential_id)
    .bind(params.presented_code)
    .bind(params.client_event_id)
    .bind(jiff_sqlx::Timestamp::from(params.occurred_at))
    .bind(params.outcome.as_str())
    .bind(params.rejection_reason)
    .execute(executor)
    .await;
    match res {
        Ok(_) => Ok(InsertScanResult::Inserted),
        Err(err) if is_unique_violation(&err) => Ok(InsertScanResult::ConflictUnique),
        Err(err) => Err(AppError::from(err)),
    }
}

pub(super) async fn list_paged(
    pool: &PgPool,
    filter: &ListScansFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ScanWithDeviceRow>, i64), AppError> {
    let count_sql = format!("SELECT COUNT(*) FROM presence_scans s {LIST_WHERE}");
    let outcome_str = filter.outcome.map(ScanOutcome::as_str);
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.device_id)
        .bind(filter.credential_id)
        .bind(outcome_str)
        .bind((filter.date_from).map(jiff_sqlx::Timestamp::from))
        .bind((filter.date_to).map(jiff_sqlx::Timestamp::from))
        .fetch_one(pool)
        .await?;
    let list_sql = format!(
        "SELECT s.id, s.device_id, s.credential_id, s.presented_code, s.client_event_id, \
                s.occurred_at, s.received_at, s.outcome, s.rejection_reason, d.name AS device_name \
         FROM presence_scans s JOIN presence_devices d ON d.id = s.device_id \
         {LIST_WHERE} ORDER BY s.occurred_at DESC, s.id ASC LIMIT $6 OFFSET $7"
    );
    let rows: Vec<ScanListDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.device_id)
        .bind(filter.credential_id)
        .bind(outcome_str)
        .bind((filter.date_from).map(jiff_sqlx::Timestamp::from))
        .bind((filter.date_to).map(jiff_sqlx::Timestamp::from))
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(ScanWithDeviceRow::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}
