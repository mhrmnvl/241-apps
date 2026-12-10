use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::SetPlacementOutcome;
use crate::shared::enums::{AdmissionStatus, AdmissionType};

async fn acquire_nis_xact_lock(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('admission_nis:' || $1::text))")
        .bind(academic_year_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(in crate::modules::enrollments) async fn write_nis(
    pool: &PgPool,
    academic_year_id: Uuid,
    changes: &[(Uuid, String)],
) -> Result<(), AppError> {
    if changes.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, academic_year_id).await?;
    let ids: Vec<Uuid> = changes.iter().map(|(id, _)| *id).collect();
    sqlx::query(
        "UPDATE admission_applications SET nis = NULL, updated_at = NOW() WHERE id = ANY($1)",
    )
    .bind(&ids)
    .execute(&mut *tx)
    .await?;
    for (app_id, nis) in changes {
        sqlx::query("UPDATE admission_applications SET nis = $2, updated_at = NOW() WHERE id = $1")
            .bind(app_id)
            .bind(nis)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::enrollments) async fn lock_nis(
    pool: &PgPool,
    academic_year_id: Uuid,
    locked_by_id: Uuid,
) -> Result<Option<DateTime<Utc>>, AppError> {
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, academic_year_id).await?;
    let locked_at: Option<DateTime<Utc>> = sqlx::query_scalar(
        "INSERT INTO admission_nis_locks (id, academic_year_id, locked_by_id) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (academic_year_id) DO NOTHING \
         RETURNING locked_at",
    )
    .bind(Uuid::new_v4())
    .bind(academic_year_id)
    .bind(locked_by_id)
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(locked_at)
}

async fn ensure_nis_unlocked_if_level_changes(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
    level_changes: bool,
) -> Result<bool, AppError> {
    if !level_changes {
        return Ok(false);
    }
    acquire_nis_xact_lock(tx, academic_year_id).await?;
    let locked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM admission_nis_locks WHERE academic_year_id = $1)",
    )
    .bind(academic_year_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(locked)
}

pub(in crate::modules::enrollments) async fn set_placement(
    pool: &PgPool,
    application_id: Uuid,
    admission_type: AdmissionType,
    target_grade_id: Uuid,
    target_grade_level: i32,
) -> Result<SetPlacementOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<(String, Option<String>, Option<i32>, Uuid)> = sqlx::query_as(
        "SELECT a.status, a.nis, a.target_grade_level, w.academic_year_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = $1 AND a.deleted_at IS NULL \
         FOR UPDATE OF a",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((status_raw, nis, current_level, academic_year_id)) = row else {
        return Ok(SetPlacementOutcome::NotFound);
    };
    let status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if matches!(
        status,
        AdmissionStatus::Enrolling | AdmissionStatus::Enrolled
    ) {
        return Ok(SetPlacementOutcome::AlreadyEnrollingOrEnrolled);
    }
    let level_changes = nis.is_some() && current_level != Some(target_grade_level);
    if ensure_nis_unlocked_if_level_changes(&mut tx, academic_year_id, level_changes).await? {
        return Ok(SetPlacementOutcome::NisLocked);
    }
    sqlx::query(
        "UPDATE admission_applications \
         SET admission_type = $2, target_grade_id = $3, target_grade_level = $4, \
             nis = CASE WHEN $5 THEN NULL ELSE nis END, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(admission_type.as_str())
    .bind(target_grade_id)
    .bind(target_grade_level)
    .bind(level_changes)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(SetPlacementOutcome::Updated {
        nis_cleared: level_changes,
    })
}

pub(in crate::modules::enrollments) async fn set_nisn(
    pool: &PgPool,
    application_id: Uuid,
    nisn: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admission_applications SET nisn = $2, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL AND (nisn IS NULL OR BTRIM(nisn) = '')",
    )
    .bind(application_id)
    .bind(nisn)
    .execute(pool)
    .await?;
    Ok(())
}
