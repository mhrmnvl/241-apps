use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::package_mapper::{
    PackageWithItemJoinRow, assemble_joined_package, attach_items_to_packages,
};
use super::{FeePackageDbRow, map_unique_error};
use crate::modules::fee_configs::domain::{FeePackageRow, NormalizedPackageItem};

const PKG_COLS: &str = "id, code, name, description, max_installment_semesters, is_active, \
    created_at, updated_at";

pub(in crate::modules::fee_configs) struct PackageWriteInput {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub max_installment_semesters: i32,
    pub is_active: bool,
}

pub(in crate::modules::fee_configs) async fn list_packages(
    pool: &PgPool,
    is_active: Option<bool>,
    search_pattern: Option<&str>,
) -> Result<Vec<FeePackageRow>, AppError> {
    let sql = format!(
        "SELECT {PKG_COLS} FROM fee_packages \
         WHERE deleted_at IS NULL \
           AND ($1::bool IS NULL OR is_active = $1) \
           AND ($2::text IS NULL OR code ILIKE $2 ESCAPE '\\' OR name ILIKE $2 ESCAPE '\\') \
         ORDER BY code ASC, id ASC"
    );
    let pkgs: Vec<FeePackageDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(is_active)
        .bind(search_pattern)
        .fetch_all(pool)
        .await?;
    attach_items_to_packages(pool, pkgs).await
}

pub async fn find_package_by_id<'e, E>(
    executor: E,
    id: Uuid,
) -> Result<Option<FeePackageRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let rows: Vec<PackageWithItemJoinRow> = sqlx::query_as(
        "SELECT p.id, p.code, p.name, p.description, p.max_installment_semesters, p.is_active, \
                p.created_at, p.updated_at, \
                i.id AS item_id, i.fee_type_id AS item_fee_type_id, i.amount AS item_amount, \
                i.sort_order AS item_sort_order, i.created_at AS item_created_at, \
                i.updated_at AS item_updated_at \
         FROM fee_packages p \
         LEFT JOIN fee_package_items i ON i.fee_package_id = p.id \
         WHERE p.id = $1 AND p.deleted_at IS NULL \
         ORDER BY i.sort_order ASC, i.id ASC",
    )
    .bind(id)
    .fetch_all(executor)
    .await?;
    Ok(assemble_joined_package(rows))
}

pub(in crate::modules::fee_configs) async fn find_package_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<FeePackageRow>, AppError> {
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM fee_packages WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    if locked.is_none() {
        return Ok(None);
    }
    find_package_by_id(&mut **tx, id).await
}

pub(in crate::modules::fee_configs) async fn find_package_by_code<'e, E>(
    executor: E,
    code: &str,
) -> Result<Option<Uuid>, AppError>
where
    E: PgExecutor<'e>,
{
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM fee_packages WHERE code = $1 AND deleted_at IS NULL")
            .bind(code)
            .fetch_optional(executor)
            .await?;
    Ok(id)
}

pub(in crate::modules::fee_configs) async fn insert_package_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &PackageWriteInput,
    items: &[NormalizedPackageItem],
) -> Result<FeePackageRow, AppError> {
    let pkg_id = Uuid::new_v4();
    let sql = format!(
        "INSERT INTO fee_packages \
            (id, code, name, description, max_installment_semesters, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING {PKG_COLS}"
    );
    let pkg: FeePackageDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(pkg_id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.description.as_deref())
        .bind(input.max_installment_semesters)
        .bind(input.is_active)
        .fetch_one(&mut **tx)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FEE_PACKAGE_CODE").with("code", &input.code),
            )
        })?;
    insert_package_items_tx(tx, pkg.id, items).await?;
    find_package_by_id(&mut **tx, pkg.id)
        .await?
        .ok_or_else(|| AppError::internal("inserted fee package missing"))
}

pub(in crate::modules::fee_configs) async fn update_package_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &PackageWriteInput,
    replacement_items: Option<&[NormalizedPackageItem]>,
) -> Result<FeePackageRow, AppError> {
    if let Some(items) = replacement_items {
        sqlx::query("DELETE FROM fee_package_items WHERE fee_package_id = $1")
            .bind(id)
            .execute(&mut **tx)
            .await?;
        insert_package_items_tx(tx, id, items).await?;
    }
    let sql = format!(
        "UPDATE fee_packages \
         SET code = $2, name = $3, description = $4, max_installment_semesters = $5, \
             is_active = $6, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {PKG_COLS}"
    );
    let _: FeePackageDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(input.description.as_deref())
        .bind(input.max_installment_semesters)
        .bind(input.is_active)
        .fetch_one(&mut **tx)
        .await
        .map_err(|err| {
            map_unique_error(
                err,
                AppError::conflict("DUPLICATE_FEE_PACKAGE_CODE").with("code", &input.code),
            )
        })?;
    find_package_by_id(&mut **tx, id)
        .await?
        .ok_or_else(|| AppError::internal("updated fee package missing"))
}

async fn insert_package_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    fee_package_id: Uuid,
    items: &[NormalizedPackageItem],
) -> Result<(), AppError> {
    for item in items {
        sqlx::query(
            "INSERT INTO fee_package_items (id, fee_package_id, fee_type_id, amount, sort_order) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(fee_package_id)
        .bind(item.fee_type_id)
        .bind(item.amount)
        .bind(item.sort_order)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
