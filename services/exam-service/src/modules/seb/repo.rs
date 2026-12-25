use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::seb::domain::SebConfigRecord;

#[derive(FromRow)]
struct SebConfigRow {
    id: Uuid,
    name: String,
    config_key: String,
    storage_key: String,
    is_active: bool,
    created_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<SebConfigRow> for SebConfigRecord {
    fn from(row: SebConfigRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            config_key: row.config_key,
            storage_key: row.storage_key,
            is_active: row.is_active,
            created_by_id: row.created_by_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

pub(super) struct NewSebConfig<'a> {
    pub id: Uuid,
    pub name: &'a str,
    pub config_key: &'a str,
    pub storage_key: &'a str,
    pub is_active: bool,
    pub created_by_id: Uuid,
}

pub(super) struct SebConfigPatch {
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

pub(super) async fn list(pool: &PgPool) -> Result<Vec<SebConfigRecord>, AppError> {
    let rows: Vec<SebConfigRow> = sqlx::query_as(
        "SELECT id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at \
         FROM seb_configs \
         ORDER BY created_at ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(super) async fn list_active(pool: &PgPool) -> Result<Vec<SebConfigRecord>, AppError> {
    let rows: Vec<SebConfigRow> = sqlx::query_as(
        "SELECT id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at \
         FROM seb_configs \
         WHERE is_active = TRUE \
         ORDER BY created_at ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(super) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SebConfigRecord>, AppError> {
    let row: Option<SebConfigRow> = sqlx::query_as(
        "SELECT id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at \
         FROM seb_configs \
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(super) async fn find_by_config_key(
    pool: &PgPool,
    config_key: &str,
) -> Result<Option<SebConfigRecord>, AppError> {
    let row: Option<SebConfigRow> = sqlx::query_as(
        "SELECT id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at \
         FROM seb_configs \
         WHERE config_key = $1",
    )
    .bind(config_key)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(super) async fn insert(
    pool: &PgPool,
    input: &NewSebConfig<'_>,
) -> Result<SebConfigRecord, AppError> {
    let res: Result<SebConfigRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO seb_configs (id, name, config_key, storage_key, is_active, created_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at",
    )
    .bind(input.id)
    .bind(input.name)
    .bind(input.config_key)
    .bind(input.storage_key)
    .bind(input.is_active)
    .bind(input.created_by_id)
    .fetch_one(pool)
    .await;
    match res {
        Ok(row) => Ok(row.into()),
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            Err(AppError::conflict("CONFIG_KEY_EXISTS"))
        }
        Err(err) => Err(AppError::from(err)),
    }
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    patch: &SebConfigPatch,
) -> Result<Option<SebConfigRecord>, AppError> {
    let row: Option<SebConfigRow> = sqlx::query_as(
        "UPDATE seb_configs \
         SET name = COALESCE($2, name), \
             is_active = COALESCE($3, is_active), \
             updated_at = NOW() \
         WHERE id = $1 \
         RETURNING id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at",
    )
    .bind(id)
    .bind(&patch.name)
    .bind(patch.is_active)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<Option<SebConfigRecord>, AppError> {
    let row: Option<SebConfigRow> = sqlx::query_as(
        "DELETE FROM seb_configs \
         WHERE id = $1 \
         RETURNING id, name, config_key, storage_key, is_active, created_by_id, created_at, updated_at",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn crud_deterministic_order_and_duplicate_key_conflict(pool: PgPool) -> TestResult {
        let actor = Uuid::new_v4();
        let id_high = Uuid::parse_str("ffffffff-ffff-4fff-8fff-ffffffffffff")?;
        let id_low = Uuid::parse_str("00000000-0000-4000-8000-000000000001")?;
        let key_a = "a".repeat(64);
        let key_b = "b".repeat(64);

        let a = insert(
            &pool,
            &NewSebConfig {
                id: id_high,
                name: "High",
                config_key: &key_a,
                storage_key: "seb-configs/high.seb",
                is_active: true,
                created_by_id: actor,
            },
        )
        .await?;
        let b = insert(
            &pool,
            &NewSebConfig {
                id: id_low,
                name: "Low",
                config_key: &key_b,
                storage_key: "seb-configs/low.seb",
                is_active: true,
                created_by_id: actor,
            },
        )
        .await?;
        sqlx::query("UPDATE seb_configs SET created_at = $1 WHERE id IN ($2, $3)")
            .bind(jiff_sqlx::Timestamp::from(a.created_at))
            .bind(a.id)
            .bind(b.id)
            .execute(&pool)
            .await?;

        let ordered = list(&pool).await?;
        assert_eq!(ordered.len(), 2);
        assert_eq!(ordered[0].id, id_low);
        assert_eq!(ordered[1].id, id_high);

        assert!(find_by_config_key(&pool, &key_a).await?.is_some());
        let dup = insert(
            &pool,
            &NewSebConfig {
                id: Uuid::new_v4(),
                name: "Dup",
                config_key: &key_a,
                storage_key: "seb-configs/dup.seb",
                is_active: true,
                created_by_id: actor,
            },
        )
        .await
        .err()
        .ok_or("expected conflict")?;
        assert_eq!(dup.status_code(), StatusCode::CONFLICT);

        let updated = update(
            &pool,
            id_high,
            &SebConfigPatch {
                name: Some("High Updated".to_owned()),
                is_active: Some(false),
            },
        )
        .await?
        .ok_or("expected updated row")?;
        assert_eq!(updated.name, "High Updated");
        assert!(!updated.is_active);
        assert!(find_by_id(&pool, id_high).await?.is_some());

        let active_rows = list_active(&pool).await?;
        assert_eq!(active_rows.len(), 1);
        assert_eq!(active_rows[0].id, id_low);

        let removed = delete(&pool, id_high)
            .await?
            .ok_or("expected deleted row")?;
        assert_eq!(removed.id, id_high);
        assert!(delete(&pool, id_high).await?.is_none());
        Ok(())
    }
}
