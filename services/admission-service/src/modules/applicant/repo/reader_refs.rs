use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::models::{ApplicationPaymentRef, ApplicationRef};
use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};

#[derive(FromRow)]
struct AppRefRow {
    id: Uuid,
    status: String,
}

#[derive(FromRow)]
struct AppPaymentRefRow {
    application_id: Uuid,
    wave_id: Uuid,
    status: String,
    payment_id: Uuid,
    payment_status: String,
}

fn parse_app_ref(row: &AppRefRow) -> Result<ApplicationRef, AppError> {
    let status = row
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(ApplicationRef { id: row.id, status })
}

pub(crate) async fn find_application_ref_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<ApplicationRef>, AppError> {
    let row: Option<AppRefRow> = sqlx::query_as(
        "SELECT id, status FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_app_ref).transpose()
}

pub(crate) async fn find_application_ref_by_id(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<ApplicationRef>, AppError> {
    let row: Option<AppRefRow> = sqlx::query_as(
        "SELECT id, status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_app_ref).transpose()
}

fn parse_payment_ref(row: &AppPaymentRefRow) -> Result<ApplicationPaymentRef, AppError> {
    let status = row
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let payment_status = row
        .payment_status
        .parse::<AdmissionPaymentStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(ApplicationPaymentRef {
        application_id: row.application_id,
        wave_id: row.wave_id,
        status,
        payment_id: row.payment_id,
        payment_status,
    })
}

pub(crate) async fn find_application_payment_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<ApplicationPaymentRef>, AppError> {
    let row: Option<AppPaymentRefRow> = sqlx::query_as(
        "SELECT a.id AS application_id, a.wave_id, a.status, p.id AS payment_id, p.status AS payment_status \
         FROM admission_applications a \
         JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.user_id = $1 AND a.deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_payment_ref).transpose()
}

pub(crate) async fn find_application_payment_by_id(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<ApplicationPaymentRef>, AppError> {
    let row: Option<AppPaymentRefRow> = sqlx::query_as(
        "SELECT a.id AS application_id, a.wave_id, a.status, p.id AS payment_id, p.status AS payment_status \
         FROM admission_applications a \
         JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.as_ref().map(parse_payment_ref).transpose()
}

pub(crate) async fn count_owned_files(
    pool: &PgPool,
    application_id: Uuid,
    file_ids: &[Uuid],
) -> Result<i64, AppError> {
    if file_ids.is_empty() {
        return Ok(0);
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM files \
         WHERE application_id = $1 AND id = ANY($2) AND deleted_at IS NULL",
    )
    .bind(application_id)
    .bind(file_ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}
