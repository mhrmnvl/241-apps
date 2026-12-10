use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::catalog::{self, CatalogRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncCatalogSummary {
    pub total_permissions: usize,
    pub newly_created_roles: usize,
    pub newly_granted_permissions: u64,
}

pub async fn sync_catalog(pool: &PgPool) -> Result<SyncCatalogSummary, AppError> {
    let mut tx = pool.begin().await?;
    let known_codes: HashSet<String> = sqlx::query_scalar("SELECT code FROM permissions")
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .collect();

    let id_by_code = upsert_permissions(&mut tx).await?;
    let mut newly_created_roles = 0usize;
    let mut newly_granted = 0u64;

    let all_ids: Vec<Uuid> = id_by_code.values().copied().collect();
    let new_codes: HashSet<String> = catalog::system_permissions()
        .iter()
        .map(|p| p.code.clone())
        .filter(|code| !known_codes.contains(code))
        .collect();

    for role in catalog::default_roles() {
        let (role_id, created, existing_grant_count) = ensure_role(&mut tx, role).await?;
        if created {
            newly_created_roles += 1;
        }
        if role.is_break_glass {
            newly_granted += grant_ids(&mut tx, role_id, &all_ids).await?;
            continue;
        }
        let should_full_seed = created || (role.structural && existing_grant_count == 0);
        if should_full_seed {
            let target_ids = resolve_ids(&role.grants, &id_by_code);
            newly_granted += grant_ids(&mut tx, role_id, &target_ids).await?;
        } else if !new_codes.is_empty() {
            let delta: Vec<String> = role
                .grants
                .iter()
                .filter(|code| new_codes.contains(*code))
                .cloned()
                .collect();
            let target_ids = resolve_ids(&delta, &id_by_code);
            newly_granted += grant_ids(&mut tx, role_id, &target_ids).await?;
        }
    }

    tx.commit().await?;
    Ok(SyncCatalogSummary {
        total_permissions: id_by_code.len(),
        newly_created_roles,
        newly_granted_permissions: newly_granted,
    })
}

async fn upsert_permissions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
) -> Result<HashMap<String, Uuid>, AppError> {
    let mut id_by_code = HashMap::with_capacity(catalog::system_permissions().len());
    for perm in catalog::system_permissions() {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO permissions (module, action, code, description, updated_at)
             VALUES ($1, $2, $3, $4, now())
             ON CONFLICT (code) DO UPDATE
             SET module = EXCLUDED.module,
                 action = EXCLUDED.action,
                 description = EXCLUDED.description,
                 updated_at = now()
             RETURNING id",
        )
        .bind(&perm.module)
        .bind(&perm.action)
        .bind(&perm.code)
        .bind(&perm.description)
        .fetch_one(&mut **tx)
        .await?;
        id_by_code.insert(perm.code.clone(), id);
    }
    Ok(id_by_code)
}

async fn ensure_role(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    role: &CatalogRole,
) -> Result<(Uuid, bool, i64), AppError> {
    let existing = sqlx::query(
        "SELECT r.id,
                (SELECT COUNT(*) FROM role_permissions rp WHERE rp.role_id = r.id) AS perm_count
         FROM roles r
         WHERE r.code = $1",
    )
    .bind(&role.code)
    .fetch_optional(&mut **tx)
    .await?;

    if let Some(row) = existing {
        let id: Uuid = row.try_get("id")?;
        let count: i64 = row.try_get("perm_count")?;
        return Ok((id, false, count));
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO roles (name, code, description, is_system, updated_at)
         VALUES ($1, $2, $3, $4, now())
         RETURNING id",
    )
    .bind(&role.name)
    .bind(&role.code)
    .bind(&role.description)
    .bind(role.structural)
    .fetch_one(&mut **tx)
    .await?;

    Ok((id, true, 0))
}

fn resolve_ids(codes: &[String], id_by_code: &HashMap<String, Uuid>) -> Vec<Uuid> {
    codes
        .iter()
        .filter_map(|code| id_by_code.get(code).copied())
        .collect()
}

async fn grant_ids(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    role_id: Uuid,
    permission_ids: &[Uuid],
) -> Result<u64, AppError> {
    if permission_ids.is_empty() {
        return Ok(0);
    }
    let result = sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT $1, pid FROM UNNEST($2::uuid[]) AS pid
         ON CONFLICT (role_id, permission_id) DO NOTHING",
    )
    .bind(role_id)
    .bind(permission_ids)
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}
