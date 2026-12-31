use std::collections::HashMap;

use axum::Json;
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::pagination::{NormalizedPagination, PaginationParams};
use sqlx::{AssertSqlSafe, PgPool};
use utoipa::ToSchema;

use super::table::{ContentKind, ContentRow, ContentTable};
use crate::state::PortalState;

pub(crate) const PUBLISHED: &str = "deleted_at IS NULL
  AND status IN ('SCHEDULED', 'PUBLISHED')
  AND published_at <= $1";

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KindCountDto<K> {
    pub kind: K,
    pub total: i64,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KindListMetaDto<K> {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub counts: Vec<KindCountDto<K>>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct KindListResponse<T, K> {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<T>,
    pub meta: KindListMetaDto<K>,
}

impl<T: Serialize, K: Serialize> IntoResponse for KindListResponse<T, K> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

async fn count_published<K: ContentKind>(
    pool: &PgPool,
    table: ContentTable,
    now: Timestamp,
) -> Result<Vec<KindCountDto<K>>, AppError> {
    let sql = format!(
        "SELECT kind, COUNT(*) FROM {} WHERE {PUBLISHED} GROUP BY kind",
        table.name()
    );
    let found: Vec<(K, i64)> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    let found: HashMap<K, i64> = found.into_iter().collect();
    Ok(K::ALL
        .iter()
        .map(|kind| KindCountDto {
            kind: *kind,
            total: found.get(kind).copied().unwrap_or(0),
        })
        .collect())
}

async fn find_published<R: ContentRow, K: ContentKind>(
    pool: &PgPool,
    kind: Option<K>,
    now: Timestamp,
    pages: NormalizedPagination,
) -> Result<Vec<R>, AppError> {
    let sql = format!(
        "SELECT {} FROM {}
         WHERE {PUBLISHED} AND ($2::varchar IS NULL OR kind = $2)
         ORDER BY published_at DESC, id ASC
         LIMIT $3 OFFSET $4",
        R::COLUMNS,
        R::TABLE.name()
    );
    let rows = sqlx::query_as(AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(kind)
        .bind(pages.limit)
        .bind(pages.offset)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn list_published<R, K, T>(
    state: &PortalState,
    kind: Option<K>,
    pages: PaginationParams,
) -> Result<KindListResponse<T, K>, AppError>
where
    R: ContentRow,
    K: ContentKind,
    T: From<R> + Serialize + DeserializeOwned,
{
    let pages = pages.validated()?;
    let NormalizedPagination { page, limit, .. } = pages;
    let table = R::TABLE.name();
    let kind_name = match kind {
        Some(kind) => {
            serde_json::to_string(&kind).map_err(|err| AppError::internal(err.to_string()))?
        }
        None => String::new(),
    };
    let load = || async {
        let now = Timestamp::now();
        let counts = count_published::<K>(&state.pool, R::TABLE, now).await?;
        let rows: Vec<R> = find_published(&state.pool, kind, now, pages).await?;
        let data = rows.into_iter().map(T::from).collect();
        Ok::<(Vec<T>, Vec<KindCountDto<K>>), AppError>((data, counts))
    };
    let (data, counts) = state
        .public_cache
        .get_or_load(format!("public:{table}:{kind_name}:{page}:{limit}"), load)
        .await?;
    let total = counts
        .iter()
        .filter(|count| kind.is_none_or(|kind| kind == count.kind))
        .map(|count| count.total)
        .sum();
    Ok(KindListResponse {
        status_code: 200,
        message: "Success".to_owned(),
        data,
        meta: KindListMetaDto {
            total,
            page,
            limit,
            counts,
        },
    })
}
