use platform_core::error::AppError;
use sqlx::{PgPool, Row};

use crate::modules::dashboard::domain::DashboardSummary;

pub(super) async fn fetch_summary(pool: &PgPool, year: i32) -> Result<DashboardSummary, AppError> {
    let row = sqlx::query(
        "WITH outgoing_counts AS (
            SELECT
                COUNT(*) FILTER (WHERE status = 'ISSUED') AS issued_count,
                COUNT(*) FILTER (WHERE status = 'DRAFT') AS draft_count,
                COUNT(*) FILTER (WHERE status = 'RESERVED') AS reserved_count
            FROM outgoing_letters
            WHERE deleted_at IS NULL
              AND letter_year = $1
         )
         SELECT
            o.issued_count AS outgoing_issued_count,
            o.draft_count AS outgoing_draft_count,
            o.reserved_count AS outgoing_reserved_count,
            (SELECT COUNT(*)
             FROM incoming_letters
             WHERE deleted_at IS NULL
               AND agenda_year = $1) AS incoming_count,
            (SELECT COUNT(*)
             FROM letter_dispositions d
             INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
             WHERE d.deleted_at IS NULL
               AND i.deleted_at IS NULL
               AND i.agenda_year = $1
               AND d.status IN ('PENDING', 'IN_PROGRESS')) AS pending_disposition_count
         FROM outgoing_counts o",
    )
    .bind(year)
    .fetch_one(pool)
    .await?;
    Ok(DashboardSummary {
        year,
        outgoing_issued_count: row.try_get("outgoing_issued_count")?,
        outgoing_draft_count: row.try_get("outgoing_draft_count")?,
        outgoing_reserved_count: row.try_get("outgoing_reserved_count")?,
        incoming_count: row.try_get("incoming_count")?,
        pending_disposition_count: row.try_get("pending_disposition_count")?,
    })
}
