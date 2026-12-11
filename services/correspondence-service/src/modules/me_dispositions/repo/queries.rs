use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::incoming::domain::DispositionStatus;
use crate::modules::me_dispositions::domain::{ListMyDispositionsFilter, MyDisposition};
use crate::modules::me_dispositions::repo::{JOINED_COLS, map_my_disposition};

const LIST_WHERE: &str = "d.assignee_user_id = $1
   AND d.deleted_at IS NULL
   AND i.deleted_at IS NULL
   AND ($2::varchar IS NULL OR d.status = $2)
   AND (
       $3::text IS NULL
       OR d.instruction ILIKE $3 ESCAPE '\\'
       OR i.origin_letter_number ILIKE $3 ESCAPE '\\'
       OR i.sender_name ILIKE $3 ESCAPE '\\'
       OR i.subject ILIKE $3 ESCAPE '\\'
       OR ($4::int IS NOT NULL AND i.agenda_number = $4)
   )";

fn ilike_pattern(raw: &str) -> String {
    let escaped = raw
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub(in crate::modules::me_dispositions) async fn list_mine(
    pool: &PgPool,
    assignee_user_id: Uuid,
    filter: &ListMyDispositionsFilter,
) -> Result<(Vec<MyDisposition>, i64), AppError> {
    let status_str = filter.status.map(DispositionStatus::as_db);
    let search_pattern = filter.search.as_deref().map(ilike_pattern);
    let count_sql = format!(
        "SELECT COUNT(*)
         FROM letter_dispositions d
         INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
         WHERE {LIST_WHERE}"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(assignee_user_id)
        .bind(status_str)
        .bind(&search_pattern)
        .bind(filter.search_agenda_number)
        .fetch_one(pool)
        .await?;
    let list_sql = format!(
        "SELECT {JOINED_COLS}
         FROM letter_dispositions d
         INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
         WHERE {LIST_WHERE}
         ORDER BY d.created_at DESC, d.id ASC
         LIMIT $5 OFFSET $6"
    );
    let rows = sqlx::query(sqlx::AssertSqlSafe(list_sql))
        .bind(assignee_user_id)
        .bind(status_str)
        .bind(&search_pattern)
        .bind(filter.search_agenda_number)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .iter()
        .map(map_my_disposition)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(in crate::modules::me_dispositions) async fn find_mine_by_id(
    pool: &PgPool,
    id: Uuid,
    assignee_user_id: Uuid,
) -> Result<Option<MyDisposition>, AppError> {
    let sql = format!(
        "SELECT {JOINED_COLS}
         FROM letter_dispositions d
         INNER JOIN incoming_letters i ON i.id = d.incoming_letter_id
         WHERE d.id = $1
           AND d.assignee_user_id = $2
           AND d.deleted_at IS NULL
           AND i.deleted_at IS NULL"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(assignee_user_id)
        .fetch_optional(pool)
        .await?;
    row.as_ref().map(map_my_disposition).transpose()
}
