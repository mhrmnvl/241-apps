use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, QueryBuilder};
use uuid::Uuid;

use super::domain::{
    BloodTypeResponseDto, ReferenceListQuery, RegionNodeResponseDto, ReligionResponseDto,
};

#[derive(FromRow)]
struct NamedRefRow {
    id: Uuid,
    name: String,
    is_active: bool,
}

#[derive(FromRow)]
struct RegionRow {
    code: String,
    name: String,
    level: String,
    parent_code: Option<String>,
}

impl From<RegionRow> for RegionNodeResponseDto {
    fn from(r: RegionRow) -> Self {
        Self {
            code: r.code,
            name: r.name,
            level: r.level,
            parent_code: r.parent_code,
        }
    }
}

async fn query_named_table(
    pool: &PgPool,
    table: &str,
    query: &ReferenceListQuery,
) -> Result<(Vec<NamedRefRow>, i64), AppError> {
    let page = query.normalized_page();
    let limit = query.normalized_limit();
    let offset = (page - 1).saturating_mul(limit);
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let mut count_qb = QueryBuilder::new(format!(
        "SELECT COUNT(*) FROM {table} WHERE deleted_at IS NULL"
    ));
    if let Some(ref pat) = search {
        count_qb.push(" AND name ILIKE ").push_bind(pat.clone());
    }
    if let Some(active) = query.is_active {
        count_qb.push(" AND is_active = ").push_bind(active);
    }
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut list_qb = QueryBuilder::new(format!(
        "SELECT id, name, is_active FROM {table} WHERE deleted_at IS NULL"
    ));
    if let Some(pat) = search {
        list_qb.push(" AND name ILIKE ").push_bind(pat);
    }
    if let Some(active) = query.is_active {
        list_qb.push(" AND is_active = ").push_bind(active);
    }
    list_qb
        .push(" ORDER BY name ASC, id ASC LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);
    let rows: Vec<NamedRefRow> = list_qb.build_query_as().fetch_all(pool).await?;
    Ok((rows, total))
}

pub async fn list_religions(
    pool: &PgPool,
    query: &ReferenceListQuery,
) -> Result<(Vec<ReligionResponseDto>, i64), AppError> {
    let (rows, total) = query_named_table(pool, "religions", query).await?;
    let items = rows
        .into_iter()
        .map(|r| ReligionResponseDto {
            id: r.id.to_string(),
            name: r.name,
            is_active: r.is_active,
        })
        .collect();
    Ok((items, total))
}

pub async fn list_blood_types(
    pool: &PgPool,
    query: &ReferenceListQuery,
) -> Result<(Vec<BloodTypeResponseDto>, i64), AppError> {
    let (rows, total) = query_named_table(pool, "blood_types", query).await?;
    let items = rows
        .into_iter()
        .map(|r| BloodTypeResponseDto {
            id: r.id.to_string(),
            name: r.name,
            is_active: r.is_active,
        })
        .collect();
    Ok((items, total))
}

pub async fn list_provinces(pool: &PgPool) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    let rows: Vec<RegionRow> = sqlx::query_as(
        "SELECT code, name, level, parent_code FROM regions WHERE level = 'PROVINCE' ORDER BY name ASC, code ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn list_region_children(
    pool: &PgPool,
    parent_code: &str,
) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    let rows: Vec<RegionRow> = sqlx::query_as(
        "SELECT code, name, level, parent_code FROM regions WHERE parent_code = $1 ORDER BY name ASC, code ASC",
    )
    .bind(parent_code)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_regions_by_codes(
    pool: &PgPool,
    codes: &[String],
) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    if codes.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<RegionRow> = sqlx::query_as(
        "SELECT code, name, level, parent_code FROM regions WHERE code = ANY($1) ORDER BY code ASC",
    )
    .bind(codes)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
