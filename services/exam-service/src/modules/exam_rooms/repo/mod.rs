pub(crate) mod allow_late;
pub(crate) mod attendance_files;
pub(crate) mod audit;
mod errors;
pub(crate) mod events;
pub(crate) mod extend_time;
pub(crate) mod monitor_queries;
pub(crate) mod monitor_sessions;
pub(crate) mod report_absences;
pub(crate) mod report_draft;
pub(crate) mod report_field_notes;
pub(crate) mod report_files;
pub(crate) mod reports;
pub(crate) mod rooms;
pub(crate) mod seat_distribute;
pub(crate) mod seats;
pub(crate) mod supervisor_queries;
pub(crate) mod supervisor_slots;
pub(crate) mod supervisors;

use service_kit::error::AppError;
use sqlx::PgConnection;

pub(crate) async fn acquire_xact_lock(conn: &mut PgConnection, key: &str) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(conn)
        .await?;
    Ok(())
}
