use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::queries::{find_nis_candidates_locked, is_nis_locked_tx};
use super::{ComposedNisTxResult, NisCandidateRow};
use crate::modules::enrollments::domain::nis_policy::NisPlan;

pub(super) async fn acquire_nis_xact_lock(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('admission_nis:' || $1::text))")
        .bind(academic_year_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn write_nis_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    changes: &[(Uuid, String)],
) -> Result<(), AppError> {
    if changes.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = changes.iter().map(|(id, _)| *id).collect();
    sqlx::query(
        "UPDATE admission_applications SET nis = NULL, updated_at = NOW() WHERE id = ANY($1)",
    )
    .bind(&ids)
    .execute(&mut **tx)
    .await?;
    for (app_id, nis) in changes {
        sqlx::query("UPDATE admission_applications SET nis = $2, updated_at = NOW() WHERE id = $1")
            .bind(app_id)
            .bind(nis)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub(in crate::modules::enrollments) async fn execute_nis_compose_tx<F>(
    pool: &PgPool,
    academic_year_id: Uuid,
    plan_fn: F,
) -> Result<ComposedNisTxResult, AppError>
where
    F: FnOnce(&[NisCandidateRow], bool) -> Result<(NisPlan, Vec<(Uuid, String)>), AppError> + Send,
{
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, academic_year_id).await?;
    let locked = is_nis_locked_tx(&mut tx, academic_year_id).await?;
    let candidates = find_nis_candidates_locked(&mut tx, academic_year_id).await?;
    let (plan, changes) = plan_fn(&candidates, locked)?;
    write_nis_in_tx(&mut tx, &changes).await?;
    tx.commit().await?;
    Ok(ComposedNisTxResult {
        candidates,
        plan,
        changes,
    })
}

#[cfg(test)]
pub(super) async fn write_nis(
    pool: &PgPool,
    academic_year_id: Uuid,
    changes: &[(Uuid, String)],
) -> Result<(), AppError> {
    if changes.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, academic_year_id).await?;
    write_nis_in_tx(&mut tx, changes).await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::enrollments) async fn lock_nis(
    pool: &PgPool,
    academic_year_id: Uuid,
    locked_by_id: Uuid,
) -> Result<Option<Timestamp>, AppError> {
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, academic_year_id).await?;
    let locked_at: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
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
    Ok(locked_at.map(jiff_sqlx::Timestamp::to_jiff))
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
