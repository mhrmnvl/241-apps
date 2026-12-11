pub(super) mod concession_repo;
pub(super) mod fee_type_repo;
mod package_mapper;
pub(super) mod package_repo;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

pub use concession_repo::list_active_concessions;
pub use fee_type_repo::{find_fee_type_by_id, find_fee_types_by_ids};
pub use package_repo::find_package_by_id;

use super::domain::{ConcessionRow, FeePackageItemRow, FeeTypeRow};
use crate::shared::enums::{BillingCycle, DiscountType};

#[derive(FromRow)]
pub(super) struct FeeTypeDbRow {
    id: Uuid,
    code: String,
    name: String,
    fund_id: Uuid,
    category_id: Uuid,
    receivable_coa_id: Uuid,
    revenue_coa_id: Uuid,
    billing_cycle: String,
    default_amount: i64,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<FeeTypeDbRow> for FeeTypeRow {
    type Error = AppError;

    fn try_from(row: FeeTypeDbRow) -> Result<Self, Self::Error> {
        let billing_cycle: BillingCycle = row
            .billing_cycle
            .parse()
            .map_err(|err| AppError::internal(format!("invalid billing_cycle: {err}")))?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            fund_id: row.fund_id,
            category_id: row.category_id,
            receivable_coa_id: row.receivable_coa_id,
            revenue_coa_id: row.revenue_coa_id,
            billing_cycle,
            default_amount: row.default_amount,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

#[derive(FromRow)]
pub(super) struct FeePackageDbRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub max_installment_semesters: i32,
    pub is_active: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct FeePackageItemDbRow {
    id: Uuid,
    fee_package_id: Uuid,
    fee_type_id: Uuid,
    amount: i64,
    sort_order: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<FeePackageItemDbRow> for FeePackageItemRow {
    fn from(row: FeePackageItemDbRow) -> Self {
        Self {
            id: row.id,
            fee_package_id: row.fee_package_id,
            fee_type_id: row.fee_type_id,
            amount: row.amount,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

#[derive(FromRow)]
pub(super) struct ConcessionDbRow {
    id: Uuid,
    user_id: Uuid,
    fee_type_id: Uuid,
    discount_type: String,
    discount_value: i64,
    effective_from: jiff_sqlx::Date,
    effective_to: Option<jiff_sqlx::Date>,
    reason: String,
    is_active: bool,
    approved_by: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<ConcessionDbRow> for ConcessionRow {
    type Error = AppError;

    fn try_from(row: ConcessionDbRow) -> Result<Self, Self::Error> {
        let discount_type: DiscountType = row
            .discount_type
            .parse()
            .map_err(|err| AppError::internal(format!("invalid discount_type: {err}")))?;
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            fee_type_id: row.fee_type_id,
            discount_type,
            discount_value: row.discount_value,
            effective_from: row.effective_from.to_jiff(),
            effective_to: row.effective_to.map(jiff_sqlx::Date::to_jiff),
            reason: row.reason,
            is_active: row.is_active,
            approved_by: row.approved_by,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(super) fn map_unique_code_error(err: sqlx::Error, entity_label: &str, code: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::Conflict {
            code: None,
            message: format!("Kode {entity_label} {code} sudah terdaftar"),
        };
    }
    AppError::from(err)
}
