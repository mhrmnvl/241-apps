use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::domain::{RolePermissionResponseDto, RoleWithPermissionsResponseDto};

#[derive(FromRow)]
pub struct RoleRow {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub is_system: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct RolePermJoinRow {
    role_id: Uuid,
    id: Uuid,
    module: String,
    action: String,
    code: String,
    description: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

pub async fn is_user_break_glass(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM user_roles ur
            JOIN roles r ON r.id = ur.role_id
            WHERE ur.user_id = $1 AND r.code = $2
         )",
    )
    .bind(user_id)
    .bind(catalog::break_glass_role_code())
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn list_roles(
    pool: &PgPool,
    include_break_glass: bool,
) -> Result<Vec<RoleWithPermissionsResponseDto>, AppError> {
    let rows: Vec<RoleRow> = if include_break_glass {
        sqlx::query_as(
            "SELECT id, name, code, description, is_system, created_at, updated_at
             FROM roles
             ORDER BY is_system DESC, name ASC, id ASC",
        )
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, name, code, description, is_system, created_at, updated_at
             FROM roles
             WHERE code <> $1
             ORDER BY is_system DESC, name ASC, id ASC",
        )
        .bind(catalog::break_glass_role_code())
        .fetch_all(pool)
        .await?
    };

    let role_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut perms_by_role = fetch_permissions_for_roles(pool, &role_ids).await?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let perms = perms_by_role.remove(&r.id).unwrap_or_default();
            assemble_role(r, perms)
        })
        .collect())
}

pub async fn find_role_row(pool: &PgPool, id: Uuid) -> Result<Option<RoleRow>, AppError> {
    let row: Option<RoleRow> = sqlx::query_as(
        "SELECT id, name, code, description, is_system, created_at, updated_at
         FROM roles
         WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn find_role_with_permissions(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<RoleWithPermissionsResponseDto>, AppError> {
    let Some(row) = find_role_row(pool, id).await? else {
        return Ok(None);
    };
    let mut perms = fetch_permissions_for_roles(pool, &[row.id]).await?;
    let list = perms.remove(&row.id).unwrap_or_default();
    Ok(Some(assemble_role(row, list)))
}

pub async fn user_exists(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

async fn fetch_permissions_for_roles(
    pool: &PgPool,
    role_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<RolePermissionResponseDto>>, AppError> {
    if role_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<RolePermJoinRow> = sqlx::query_as(
        "SELECT rp.role_id, p.id, p.module, p.action, p.code, p.description, p.created_at, p.updated_at
         FROM role_permissions rp
         JOIN permissions p ON p.id = rp.permission_id
         WHERE rp.role_id = ANY($1)
         ORDER BY p.code ASC, p.id ASC",
    )
    .bind(role_ids)
    .fetch_all(pool)
    .await?;

    let mut map: HashMap<Uuid, Vec<RolePermissionResponseDto>> = HashMap::new();
    for r in rows {
        map.entry(r.role_id)
            .or_default()
            .push(RolePermissionResponseDto {
                id: r.id.to_string(),
                module: r.module,
                action: r.action,
                code: r.code,
                description: r.description,
                created_at: r.created_at.to_jiff(),
                updated_at: r.updated_at.to_jiff(),
            });
    }
    Ok(map)
}

fn assemble_role(
    r: RoleRow,
    permissions: Vec<RolePermissionResponseDto>,
) -> RoleWithPermissionsResponseDto {
    RoleWithPermissionsResponseDto {
        id: r.id.to_string(),
        name: r.name,
        code: r.code,
        description: r.description,
        is_system: r.is_system,
        created_at: r.created_at.to_jiff(),
        updated_at: r.updated_at.to_jiff(),
        permissions,
    }
}
