pub(crate) mod commands;
pub(crate) mod internal;
pub(crate) mod internal_counts;
pub(crate) mod placements;
pub(crate) mod queries;
pub(crate) mod tx_queries;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::enrollments::domain::capacity_lock_key;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct EnrollmentRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub status: String,
    pub enrolled_at: jiff_sqlx::Timestamp,
    pub ended_at: Option<jiff_sqlx::Timestamp>,
    pub note: Option<String>,
    pub student_user_id: Uuid,
    pub student_nis: String,
    pub student_nisn: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct RawEnrollmentRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub status: String,
}

pub(crate) async fn acquire_capacity_lock(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    let key = capacity_lock_key(classroom_id, semester_id);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&key)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn acquire_capacity_locks(
    tx: &mut Transaction<'_, Postgres>,
    sorted_keys: &[String],
) -> Result<(), AppError> {
    for key in sorted_keys {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(key)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
