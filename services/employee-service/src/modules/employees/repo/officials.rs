use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::positions::domain::OfficialCode;

#[derive(FromRow)]
pub(in crate::modules::employees) struct OfficialRow {
    pub code: OfficialCode,
    pub employee_id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    pub nip: Option<String>,
}

pub(in crate::modules::employees) async fn list_holders(
    pool: &PgPool,
    codes: &[OfficialCode],
) -> Result<Vec<OfficialRow>, AppError> {
    Ok(sqlx::query_as(
        "SELECT p.code::text AS code, e.id AS employee_id, e.user_id, p.name AS title, e.nip
         FROM positions p
         JOIN employee_positions ep ON ep.position_id = p.id AND ep.deleted_at IS NULL
         JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
         WHERE p.code = ANY($1::text[]) AND p.deleted_at IS NULL AND p.is_active = true
         ORDER BY array_position($1::text[], p.code::text), ep.is_primary DESC, ep.hire_date DESC, ep.id",
    )
    .bind(codes)
    .fetch_all(pool)
    .await?)
}
