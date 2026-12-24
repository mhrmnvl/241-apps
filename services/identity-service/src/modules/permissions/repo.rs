use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::catalog;
use crate::modules::permissions::domain::{
    PermissionCatalogItemResponseDto, PermissionItemResponseDto,
};

const MAIN_ACTIONS: [&str; 4] = ["read", "create", "update", "delete"];

#[derive(FromRow)]
struct PermissionRow {
    id: Uuid,
    module: String,
    action: String,
    code: String,
    description: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<PermissionRow> for PermissionItemResponseDto {
    fn from(r: PermissionRow) -> Self {
        Self {
            id: r.id.to_string(),
            module: r.module,
            action: r.action,
            code: r.code,
            description: r.description,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        }
    }
}

pub async fn list_all(pool: &PgPool) -> Result<Vec<PermissionCatalogItemResponseDto>, AppError> {
    let rows: Vec<PermissionRow> = sqlx::query_as(
        "SELECT id, module, action, code, description, created_at, updated_at
         FROM permissions
         ORDER BY module ASC, action ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut items: Vec<_> = rows.into_iter().map(named).collect();
    items.sort_by_cached_key(|item| {
        let app = catalog::permission_apps()
            .iter()
            .position(|meta| meta.key == item.app);
        let action = MAIN_ACTIONS
            .iter()
            .position(|action| *action == item.action)
            .unwrap_or(MAIN_ACTIONS.len());
        (app, item.module_label.to_lowercase(), action)
    });
    Ok(items)
}

fn named(row: PermissionRow) -> PermissionCatalogItemResponseDto {
    let label = |known: Option<&str>, raw: &str| known.unwrap_or(raw).to_owned();
    let app = catalog::app_for_module(&row.module);
    PermissionCatalogItemResponseDto {
        app: app.to_owned(),
        app_label: label(catalog::app_label(app), app),
        id: row.id.to_string(),
        module_label: label(catalog::module_label(&row.module), &row.module),
        action_label: label(catalog::action_label(&row.action), &row.action),
        module: row.module,
        action: row.action,
        code: row.code,
        description: row.description,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
    }
}

pub async fn create_permission(
    pool: &PgPool,
    module: &str,
    action: &str,
    code: &str,
    description: Option<&str>,
) -> Result<PermissionItemResponseDto, AppError> {
    let row: Result<PermissionRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO permissions (module, action, code, description)
         VALUES ($1, $2, $3, $4)
         RETURNING id, module, action, code, description, created_at, updated_at",
    )
    .bind(module)
    .bind(action)
    .bind(code)
    .bind(description)
    .fetch_one(pool)
    .await;
    match row {
        Ok(p) => Ok(p.into()),
        Err(err) if is_unique(&err) => Err(AppError::conflict("PERMISSION_CODE_EXISTS")),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_permission(
    pool: &PgPool,
    id: Uuid,
    description: &PatchField<String>,
) -> Result<Option<PermissionItemResponseDto>, AppError> {
    let (set_desc, desc_val) = match description {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(v.as_str())),
    };
    let row: Option<PermissionRow> = sqlx::query_as(
        "UPDATE permissions
         SET description = CASE WHEN $2 THEN $3 ELSE description END,
             updated_at = now()
         WHERE id = $1
         RETURNING id, module, action, code, description, created_at, updated_at",
    )
    .bind(id)
    .bind(set_desc)
    .bind(desc_val)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn delete_permission(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let affected = sqlx::query("DELETE FROM permissions WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(affected > 0)
}

pub async fn role_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM roles WHERE id = $1)")
        .bind(id)
        .fetch_one(pool)
        .await?;
    Ok(exists)
}

pub async fn permission_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM permissions WHERE id = $1)")
            .bind(id)
            .fetch_one(pool)
            .await?;
    Ok(exists)
}

pub async fn assign_to_role(
    pool: &PgPool,
    role_id: Uuid,
    permission_id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query("INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2)")
        .bind(role_id)
        .bind(permission_id)
        .execute(pool)
        .await;
    match res {
        Ok(_) => Ok(()),
        Err(err) if is_unique(&err) => Err(AppError::conflict("PERMISSION_ALREADY_ASSIGNED")),
        Err(err) => Err(err.into()),
    }
}

pub async fn remove_from_role(
    pool: &PgPool,
    role_id: Uuid,
    permission_id: Uuid,
) -> Result<bool, AppError> {
    let affected =
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
            .execute(pool)
            .await?
            .rows_affected();
    Ok(affected > 0)
}

fn is_unique(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}
