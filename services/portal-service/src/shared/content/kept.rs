use service_kit::error::AppError;
use service_kit::pagination::{NormalizedPagination, PaginationParams};
use service_kit::response::PaginatedResponse;
use sqlx::{AssertSqlSafe, Encode, PgPool, Postgres, Type};

use super::table::ContentRow;
use crate::shared::visibility::ContentStatus;

const KEPT: &str = "($1::boolean OR deleted_at IS NULL)
  AND ($3::varchar IS NULL OR status = $3)";

pub(crate) trait KindValue:
    Copy + Send + Type<Postgres> + for<'q> Encode<'q, Postgres> + 'static
{
}

impl<K> KindValue for K where
    K: Copy + Send + Type<Postgres> + for<'q> Encode<'q, Postgres> + 'static
{
}

pub(crate) struct KeptFilter<K> {
    pub kind: Option<K>,
    pub status: Option<ContentStatus>,
    pub include_deleted: bool,
}

pub(crate) async fn list_kept<R: ContentRow, K: KindValue, T: From<R>>(
    pool: &PgPool,
    filter: KeptFilter<K>,
    pages: PaginationParams,
) -> Result<PaginatedResponse<T>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: pages.page,
        limit: pages.limit.or(Some(10)),
    }
    .validated()?;
    let table = R::TABLE.name();
    let kind = match filter.kind {
        Some(_) => "kind = $2",
        None => "$2::varchar IS NULL",
    };
    let total = format!("SELECT COUNT(*) FROM {table} WHERE {KEPT} AND {kind}");
    let total: i64 = sqlx::query_scalar(AssertSqlSafe(total))
        .bind(filter.include_deleted)
        .bind(filter.kind)
        .bind(filter.status)
        .fetch_one(pool)
        .await?;
    let rows = format!(
        "SELECT {} FROM {table} WHERE {KEPT} AND {kind}
         ORDER BY created_at DESC, id ASC
         LIMIT $4 OFFSET $5",
        R::COLUMNS
    );
    let rows: Vec<R> = sqlx::query_as(AssertSqlSafe(rows))
        .bind(filter.include_deleted)
        .bind(filter.kind)
        .bind(filter.status)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let items = rows.into_iter().map(T::from).collect();
    Ok(PaginatedResponse::new(items, total, page, limit))
}
