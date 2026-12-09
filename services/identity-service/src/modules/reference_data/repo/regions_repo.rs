use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};

use crate::modules::reference_data::domain::RegionNodeResponseDto;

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
