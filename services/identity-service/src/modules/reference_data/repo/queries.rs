use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, QueryBuilder};
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, ReferenceListQuery, ReligionResponseDto,
};

#[derive(FromRow)]
pub struct NamedRefRow {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

impl From<NamedRefRow> for ReligionResponseDto {
    fn from(r: NamedRefRow) -> Self {
        Self {
            id: r.id.to_string(),
            name: r.name,
            is_active: r.is_active,
        }
    }
}

impl From<NamedRefRow> for BloodTypeResponseDto {
    fn from(r: NamedRefRow) -> Self {
        Self {
            id: r.id.to_string(),
            name: r.name,
            is_active: r.is_active,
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
    Ok((rows.into_iter().map(Into::into).collect(), total))
}

pub async fn list_blood_types(
    pool: &PgPool,
    query: &ReferenceListQuery,
) -> Result<(Vec<BloodTypeResponseDto>, i64), AppError> {
    let (rows, total) = query_named_table(pool, "blood_types", query).await?;
    Ok((rows.into_iter().map(Into::into).collect(), total))
}

pub async fn find_religion_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ReligionResponseDto>, AppError> {
    let row: Option<NamedRefRow> = sqlx::query_as(
        "SELECT id, name, is_active FROM religions WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn find_blood_type_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<BloodTypeResponseDto>, AppError> {
    let row: Option<NamedRefRow> = sqlx::query_as(
        "SELECT id, name, is_active FROM blood_types WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn list_active_religions(pool: &PgPool) -> Result<Vec<ReligionResponseDto>, AppError> {
    let rows: Vec<NamedRefRow> = sqlx::query_as(
        "SELECT id, name, is_active FROM religions
         WHERE is_active = true AND deleted_at IS NULL
         ORDER BY name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_religions_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ReligionResponseDto>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<NamedRefRow> = sqlx::query_as(
        "SELECT id, name, is_active FROM religions
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY name ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_blood_types_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<BloodTypeResponseDto>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<NamedRefRow> = sqlx::query_as(
        "SELECT id, name, is_active FROM blood_types
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY name ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
