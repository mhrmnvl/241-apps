use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use super::repo::patch_str_parts;
use crate::shared::types::AttendanceStatus;

pub(crate) struct BulkAttendanceUpsertItem {
    pub enrollment_id: Uuid,
    pub status: AttendanceStatus,
    pub note: PatchField<String>,
}

pub(crate) async fn bulk_upsert_tx(
    pool: &PgPool,
    date: Date,
    schedule_id: Option<Uuid>,
    records: &[BulkAttendanceUpsertItem],
) -> Result<i64, AppError> {
    let mut tx = pool.begin().await?;
    for record in records {
        let (note_mode, note_val) = patch_str_parts(record.note.clone());
        sqlx::query(
            "INSERT INTO attendances (enrollment_id, schedule_id, date, status, note) \
             VALUES ($1, $2, $3, $4, CASE WHEN $5 = 1 THEN $6 ELSE NULL END) \
             ON CONFLICT (enrollment_id, date, schedule_id) DO UPDATE SET \
                 status = EXCLUDED.status, \
                 note = CASE WHEN $5 = 1 THEN $6 WHEN $5 = 2 THEN NULL ELSE attendances.note END, \
                 deleted_at = NULL",
        )
        .bind(record.enrollment_id)
        .bind(schedule_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(record.status.as_str())
        .bind(note_mode)
        .bind(note_val)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(i64::try_from(records.len()).unwrap_or(i64::MAX))
}
