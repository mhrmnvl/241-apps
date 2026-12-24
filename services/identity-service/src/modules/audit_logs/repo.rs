use platform_core::error::AppError;
use platform_core::sql::contains_pattern;
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::domain::{
    AuditLogEntryResponseDto, AuditLogStatsResponseDto, IngestAuditLogDto, ListAuditLogsQuery,
};

#[derive(FromRow)]
struct AuditLogRow {
    id: Uuid,
    user_id: Option<Uuid>,
    username: Option<String>,
    action: String,
    resource: String,
    resource_id: Option<Uuid>,
    metadata: Option<serde_json::Value>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    created_at: jiff_sqlx::Timestamp,
}

impl From<AuditLogRow> for AuditLogEntryResponseDto {
    fn from(r: AuditLogRow) -> Self {
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.map(|u| u.to_string()),
            username: r.username,
            action: r.action,
            resource: r.resource,
            resource_id: r.resource_id.map(|u| u.to_string()),
            metadata: r.metadata,
            ip_address: r.ip_address,
            user_agent: r.user_agent,
            created_at: r.created_at.to_jiff(),
        }
    }
}

pub async fn insert_audit_log<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    dto: &IngestAuditLogDto,
) -> Result<AuditLogEntryResponseDto, AppError> {
    let row: AuditLogRow = sqlx::query_as(
        "INSERT INTO audit_logs
            (user_id, action, resource, resource_id, metadata, ip_address, user_agent)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, user_id, (SELECT u.username FROM users u WHERE u.id = user_id) AS username, action, resource, resource_id, metadata, ip_address, user_agent, created_at",
    )
    .bind(dto.user_id)
    .bind(dto.action.trim())
    .bind(dto.resource.trim())
    .bind(dto.resource_id)
    .bind(&dto.metadata)
    .bind(dto.ip_address.as_deref())
    .bind(dto.user_agent.as_deref())
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub async fn list_audit_logs(
    pool: &PgPool,
    query: &ListAuditLogsQuery,
    limit: i64,
    offset: i64,
) -> Result<(Vec<AuditLogEntryResponseDto>, i64), AppError> {
    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM audit_logs WHERE 1=1");
    apply_filters(&mut count_qb, query);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT id, user_id, (SELECT u.username FROM users u WHERE u.id = user_id) AS username, action, resource, resource_id, metadata, ip_address, user_agent, created_at
         FROM audit_logs WHERE 1=1",
    );
    apply_filters(&mut qb, query);
    qb.push(" ORDER BY created_at DESC, id ASC LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);

    let rows: Vec<AuditLogRow> = qb.build_query_as().fetch_all(pool).await?;
    Ok((rows.into_iter().map(Into::into).collect(), total))
}

fn apply_filters(qb: &mut QueryBuilder<Postgres>, query: &ListAuditLogsQuery) {
    if let Some(uid) = query.user_id {
        qb.push(" AND user_id = ").push_bind(uid);
    }
    if let Some(act) = query
        .action
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND action = ").push_bind(act);
    }
    if let Some(res) = query
        .resource
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        qb.push(" AND resource = ").push_bind(res);
    }
    if let Some(pat) = contains_pattern(query.search.as_deref()) {
        qb.push(" AND (action ILIKE ")
            .push_bind(pat.clone())
            .push(" OR resource ILIKE ")
            .push_bind(pat.clone())
            .push(" OR ip_address ILIKE ")
            .push_bind(pat.clone())
            .push(" OR user_agent ILIKE ")
            .push_bind(pat)
            .push(")");
    }
}

pub async fn get_stats(pool: &PgPool) -> Result<AuditLogStatsResponseDto, AppError> {
    let row: (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*)::bigint,
                COUNT(*) FILTER (WHERE created_at >= now() - interval '24 hours')::bigint
         FROM audit_logs",
    )
    .fetch_one(pool)
    .await?;
    Ok(AuditLogStatsResponseDto {
        total: row.0,
        since: row.1,
    })
}
