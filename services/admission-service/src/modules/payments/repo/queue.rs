use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::queue_rows::{EligibleAppDbRow, InternalPaymentDbRow, PaymentQueueDbRow};
use crate::modules::payments::domain::dto::{
    EligibleApplicationDto, InternalPaymentDto, PaymentQueueCountsDto, PaymentQueueRowDto,
    PaymentQueueStatus,
};
use crate::shared::enums::AdmissionPaymentStatus;
use crate::shared::http_utils::escape_like;

const QUEUE_SELECT: &str = "\
    SELECT p.id AS payment_id, a.id AS application_id, a.user_id AS app_user_id, \
           a.registration_number, a.full_name AS applicant_name, a.status AS application_status, \
           w.id AS wave_id, w.name AS wave_name, p.amount, p.status, p.note, p.bank_name, \
           p.sender_account_name, p.transfer_date, \
           ba.id AS ba_id, ba.bank_name AS ba_bank_name, ba.account_number AS ba_account_number, \
           ba.account_holder AS ba_account_holder, \
           f.id AS f_id, f.original_name AS f_original_name, f.mime_type AS f_mime_type, \
           f.storage_key AS f_storage_key, f.uploaded_by AS f_uploaded_by, \
           p.verified_by_id, p.verified_at, p.updated_at \
    FROM admission_payments p \
    JOIN admission_applications a ON a.id = p.application_id \
    JOIN admission_waves w ON w.id = a.wave_id \
    LEFT JOIN admission_bank_accounts ba ON ba.id = p.bank_account_id \
    LEFT JOIN files f ON f.id = p.proof_file_id AND f.deleted_at IS NULL \
    WHERE a.deleted_at IS NULL \
      AND ($1::uuid IS NULL OR a.wave_id = $1) \
      AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\')";

fn search_pattern(search: Option<&str>) -> Option<String> {
    search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", escape_like(s)))
}

async fn count_queue_tabs(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<PaymentQueueCountsDto, AppError> {
    let grouped: Vec<(String, i64)> = sqlx::query_as(
        "SELECT p.status, COUNT(*)::bigint \
         FROM admission_payments p \
         JOIN admission_applications a ON a.id = p.application_id \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\') \
           AND p.status IN ('PENDING', 'VERIFIED', 'REJECTED') \
         GROUP BY p.status",
    )
    .bind(wave_id)
    .bind(pattern)
    .fetch_all(pool)
    .await?;
    let counts: HashMap<String, i64> = grouped.into_iter().collect();
    Ok(PaymentQueueCountsDto {
        pending: counts.get("PENDING").copied().unwrap_or(0),
        verified: counts.get("VERIFIED").copied().unwrap_or(0),
        rejected: counts.get("REJECTED").copied().unwrap_or(0),
    })
}

pub(in crate::modules::payments) async fn find_payment_queue(
    pool: &PgPool,
    status: PaymentQueueStatus,
    search: Option<&str>,
    wave_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<PaymentQueueRowDto>, i64, PaymentQueueCountsDto), AppError> {
    let pattern = search_pattern(search);
    let counts = count_queue_tabs(pool, wave_id, pattern.as_deref()).await?;
    let total = match status {
        PaymentQueueStatus::Pending => counts.pending,
        PaymentQueueStatus::Verified => counts.verified,
        PaymentQueueStatus::Rejected => counts.rejected,
    };
    let dir = if status == PaymentQueueStatus::Pending {
        "ASC"
    } else {
        "DESC"
    };
    let sql = format!(
        "{QUEUE_SELECT} AND p.status = $3 ORDER BY p.updated_at {dir}, p.id ASC LIMIT $4 OFFSET $5"
    );
    let rows: Vec<PaymentQueueDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(pattern.as_deref())
        .bind(status.as_str())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(PaymentQueueRowDto::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total, counts))
}

pub(in crate::modules::payments) async fn find_eligible_applications(
    pool: &PgPool,
    search: Option<&str>,
    limit: i64,
) -> Result<Vec<EligibleApplicationDto>, AppError> {
    let pattern = search_pattern(search);
    let rows: Vec<EligibleAppDbRow> = sqlx::query_as(
        "SELECT a.id AS application_id, a.registration_number, a.full_name AS applicant_name, \
                a.status AS application_status, w.name AS wave_name, p.amount \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.deleted_at IS NULL \
           AND a.status IN ('DRAFT', 'SUBMITTED', 'REVISION_NEEDED') \
           AND p.status <> 'VERIFIED' \
           AND ($1::text IS NULL OR a.full_name ILIKE $1 ESCAPE '\\' OR a.registration_number ILIKE $1 ESCAPE '\\') \
         ORDER BY a.full_name ASC, a.id ASC \
         LIMIT $2",
    )
    .bind(pattern.as_deref())
    .bind(limit)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(EligibleApplicationDto::try_from)
        .collect()
}

pub async fn find_internal_payments(
    pool: &PgPool,
    statuses: &[AdmissionPaymentStatus],
    limit: i64,
) -> Result<Vec<InternalPaymentDto>, AppError> {
    let status_filter: Option<Vec<&str>> = if statuses.is_empty() {
        None
    } else {
        Some(statuses.iter().map(|s| s.as_str()).collect())
    };
    let rows: Vec<InternalPaymentDbRow> = sqlx::query_as(
        "SELECT p.id AS payment_id, a.id AS application_id, a.registration_number, \
                a.full_name AS applicant_name, w.name AS wave_name, p.amount, p.status, \
                p.transfer_date, p.verified_at, \
                ba.id AS ba_id, ba.bank_name AS ba_bank_name, ba.account_number AS ba_account_number, \
                ba.account_holder AS ba_account_holder \
         FROM admission_payments p \
         JOIN admission_applications a ON a.id = p.application_id \
         JOIN admission_waves w ON w.id = a.wave_id \
         LEFT JOIN admission_bank_accounts ba ON ba.id = p.bank_account_id \
         WHERE a.deleted_at IS NULL \
           AND ($1::text[] IS NULL OR p.status = ANY($1)) \
         ORDER BY p.updated_at DESC, p.id ASC \
         LIMIT $2",
    )
    .bind(status_filter)
    .bind(limit.clamp(1, 1000))
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(InternalPaymentDto::try_from).collect()
}
