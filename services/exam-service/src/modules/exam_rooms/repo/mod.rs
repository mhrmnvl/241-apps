pub(crate) mod allow_late;
pub(crate) mod audit;
pub(crate) mod events;
pub(crate) mod extend_time;
pub(crate) mod rooms;
pub(crate) mod seat_distribute;
pub(crate) mod seats;
pub(crate) mod supervisor_slots;
pub(crate) mod supervisors;

use sqlx::PgConnection;

use crate::error::ExamError;

pub(crate) async fn acquire_xact_lock(conn: &mut PgConnection, key: &str) -> Result<(), ExamError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(conn)
        .await?;
    Ok(())
}
