use std::io::BufRead;

use platform_core::error::AppError;
use sqlx::PgPool;

const BATCH_SIZE: usize = 2_000;

struct RegionRow {
    code: String,
    name: String,
    level: String,
    parent_code: Option<String>,
}

pub async fn seed_regions_from_reader<R: BufRead>(
    pool: &PgPool,
    reader: R,
) -> Result<u64, AppError> {
    let mut batch = Vec::with_capacity(BATCH_SIZE);
    let mut total = 0u64;

    for line_res in reader.lines() {
        let line = line_res
            .map_err(|err| AppError::internal(format!("failed reading regions data: {err}")))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        batch.push(parse_tsv_line(trimmed)?);
        if batch.len() >= BATCH_SIZE {
            total += flush_batch(pool, &batch).await?;
            batch.clear();
        }
    }
    if !batch.is_empty() {
        total += flush_batch(pool, &batch).await?;
    }
    Ok(total)
}

fn parse_tsv_line(line: &str) -> Result<RegionRow, AppError> {
    let parts: Vec<&str> = line.split('\t').collect();
    if parts.len() < 3 {
        return Err(AppError::bad_request(
            "Format baris wilayah TSV tidak valid",
        ));
    }
    let parent_code = parts
        .get(3)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    Ok(RegionRow {
        code: parts[0].trim().to_owned(),
        name: parts[1].trim().to_owned(),
        level: parts[2].trim().to_owned(),
        parent_code,
    })
}

async fn flush_batch(pool: &PgPool, rows: &[RegionRow]) -> Result<u64, AppError> {
    let codes: Vec<String> = rows.iter().map(|r| r.code.clone()).collect();
    let names: Vec<String> = rows.iter().map(|r| r.name.clone()).collect();
    let levels: Vec<String> = rows.iter().map(|r| r.level.clone()).collect();
    let parents: Vec<Option<String>> = rows.iter().map(|r| r.parent_code.clone()).collect();

    let result = sqlx::query(
        "INSERT INTO regions (code, name, level, parent_code)
         SELECT * FROM UNNEST($1::varchar[], $2::varchar[], $3::varchar[], $4::varchar[])
         ON CONFLICT (code) DO UPDATE
         SET name = EXCLUDED.name,
             level = EXCLUDED.level,
             parent_code = EXCLUDED.parent_code",
    )
    .bind(&codes)
    .bind(&names)
    .bind(&levels)
    .bind(&parents)
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}
