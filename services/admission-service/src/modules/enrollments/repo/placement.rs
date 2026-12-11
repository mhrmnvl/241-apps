use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::SetPlacementOutcome;
use super::commands::acquire_nis_xact_lock;
use super::queries::is_nis_locked_tx;
use crate::shared::enums::{AdmissionStatus, AdmissionType};

const MAX_YEAR_RETRY: usize = 5;

enum PlacementAttempt {
    Done(SetPlacementOutcome),
    RetryYear(Uuid),
}

async fn fetch_app_academic_year(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    sqlx::query_scalar(
        "SELECT w.academic_year_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

async fn update_placement_row(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    admission_type: AdmissionType,
    target_grade_id: Uuid,
    target_grade_level: i32,
    level_changes: bool,
) -> Result<(), AppError> {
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
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn try_set_placement_in_tx(
    pool: &PgPool,
    expected_ay_id: Uuid,
    application_id: Uuid,
    admission_type: AdmissionType,
    target_grade_id: Uuid,
    target_grade_level: i32,
) -> Result<PlacementAttempt, AppError> {
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, expected_ay_id).await?;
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
    let Some((status_raw, nis, current_level, actual_ay_id)) = row else {
        return Ok(PlacementAttempt::Done(SetPlacementOutcome::NotFound));
    };
    if actual_ay_id != expected_ay_id {
        tx.rollback().await?;
        return Ok(PlacementAttempt::RetryYear(actual_ay_id));
    }
    let status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if matches!(
        status,
        AdmissionStatus::Enrolling | AdmissionStatus::Enrolled
    ) {
        return Ok(PlacementAttempt::Done(
            SetPlacementOutcome::AlreadyEnrollingOrEnrolled,
        ));
    }
    let level_changes = nis.is_some() && current_level != Some(target_grade_level);
    if level_changes && is_nis_locked_tx(&mut tx, actual_ay_id).await? {
        return Ok(PlacementAttempt::Done(SetPlacementOutcome::NisLocked));
    }
    update_placement_row(
        &mut tx,
        application_id,
        admission_type,
        target_grade_id,
        target_grade_level,
        level_changes,
    )
    .await?;
    tx.commit().await?;
    Ok(PlacementAttempt::Done(SetPlacementOutcome::Updated {
        nis_cleared: level_changes,
    }))
}

pub(in crate::modules::enrollments) async fn set_placement(
    pool: &PgPool,
    application_id: Uuid,
    admission_type: AdmissionType,
    target_grade_id: Uuid,
    target_grade_level: i32,
) -> Result<SetPlacementOutcome, AppError> {
    let Some(mut ay_id) = fetch_app_academic_year(pool, application_id).await? else {
        return Ok(SetPlacementOutcome::NotFound);
    };
    for _ in 0..MAX_YEAR_RETRY {
        match try_set_placement_in_tx(
            pool,
            ay_id,
            application_id,
            admission_type,
            target_grade_id,
            target_grade_level,
        )
        .await?
        {
            PlacementAttempt::Done(outcome) => return Ok(outcome),
            PlacementAttempt::RetryYear(next_ay) => ay_id = next_ay,
        }
    }
    Err(AppError::conflict(
        "APPLICATION_CHANGED",
        "Gelombang pendaftar berubah, coba lagi",
    ))
}
