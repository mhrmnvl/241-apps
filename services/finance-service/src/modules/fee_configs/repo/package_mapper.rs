use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{FeePackageDbRow, FeePackageItemDbRow};
use crate::modules::fee_configs::domain::{FeePackageItemRow, FeePackageRow};

const ITEM_COLS: &str = "id, fee_package_id, fee_type_id, amount, sort_order, \
    created_at, updated_at";

#[derive(FromRow)]
pub(super) struct PackageWithItemJoinRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    max_installment_semesters: i32,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    item_id: Option<Uuid>,
    item_fee_type_id: Option<Uuid>,
    item_amount: Option<i64>,
    item_sort_order: Option<i32>,
    item_created_at: Option<jiff_sqlx::Timestamp>,
    item_updated_at: Option<jiff_sqlx::Timestamp>,
}

pub(super) async fn attach_items_to_packages(
    pool: &PgPool,
    pkgs: Vec<FeePackageDbRow>,
) -> Result<Vec<FeePackageRow>, AppError> {
    if pkgs.is_empty() {
        return Ok(Vec::new());
    }
    let pkg_ids: Vec<Uuid> = pkgs.iter().map(|p| p.id).collect();
    let sql = format!(
        "SELECT {ITEM_COLS} FROM fee_package_items \
         WHERE fee_package_id = ANY($1) \
         ORDER BY sort_order ASC, id ASC"
    );
    let item_rows: Vec<FeePackageItemDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&pkg_ids)
        .fetch_all(pool)
        .await?;
    let mut by_pkg: HashMap<Uuid, Vec<FeePackageItemRow>> = HashMap::new();
    for item in item_rows.into_iter().map(FeePackageItemRow::from) {
        by_pkg.entry(item.fee_package_id).or_default().push(item);
    }
    Ok(pkgs
        .into_iter()
        .map(|p| FeePackageRow {
            items: by_pkg.remove(&p.id).unwrap_or_default(),
            id: p.id,
            code: p.code,
            name: p.name,
            description: p.description,
            max_installment_semesters: p.max_installment_semesters,
            is_active: p.is_active,
            created_at: p.created_at.to_jiff(),
            updated_at: p.updated_at.to_jiff(),
        })
        .collect())
}

pub(super) fn assemble_joined_package(rows: Vec<PackageWithItemJoinRow>) -> Option<FeePackageRow> {
    let first = rows.first()?;
    let mut pkg = FeePackageRow {
        id: first.id,
        code: first.code.clone(),
        name: first.name.clone(),
        description: first.description.clone(),
        max_installment_semesters: first.max_installment_semesters,
        is_active: first.is_active,
        created_at: first.created_at.to_jiff(),
        updated_at: first.updated_at.to_jiff(),
        items: Vec::new(),
    };
    for row in rows {
        if let (Some(id), Some(ft_id), Some(amount), Some(sort_order), Some(created), Some(upd)) = (
            row.item_id,
            row.item_fee_type_id,
            row.item_amount,
            row.item_sort_order,
            row.item_created_at,
            row.item_updated_at,
        ) {
            pkg.items.push(FeePackageItemRow {
                id,
                fee_package_id: pkg.id,
                fee_type_id: ft_id,
                amount,
                sort_order,
                created_at: created.to_jiff(),
                updated_at: upd.to_jiff(),
            });
        }
    }
    Some(pkg)
}
