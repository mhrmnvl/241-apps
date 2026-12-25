mod item_mapper;
pub(in crate::modules::cashier_deposits) mod lock_sources;
pub(in crate::modules::cashier_deposits) mod reader;
pub(in crate::modules::cashier_deposits) mod unremitted;
pub(in crate::modules::cashier_deposits) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::{CashierDepositItemRow, CashierDepositRow};
use crate::shared::enums::{CashierDepositSourceType, CashierDepositStatus};

pub(super) const DEPOSIT_COLS: &str = "\
    id, deposit_number, deposit_date, submitted_by_id, submitted_at, \
    received_by_id, received_at, total_amount, status, note, \
    rejection_reason, created_at, updated_at";

pub(super) const SELECT_DEPOSIT_ITEMS_SQL: &str = "\
    SELECT \
        cdi.id, cdi.deposit_id, cdi.source_type, \
        cdi.payment_id, cdi.savings_transaction_id, cdi.cash_transaction_id, \
        cdi.amount, cdi.is_active, cdi.created_at, \
        sp.receipt_number AS payment_receipt_number, \
        sp.payment_date AS payment_date, \
        sp.payer_user_id AS payment_payer_user_id, \
        sp.status AS payment_status, \
        first_bill.payer_name_snapshot AS payment_payer_name, \
        first_bill.payer_code_snapshot AS payment_payer_code, \
        sst.slip_number AS savings_slip_number, \
        sst.transaction_date AS savings_date, \
        sst.status AS savings_status, \
        sst.note AS savings_note, \
        ssa.user_id AS savings_user_id, \
        ct.document_number AS cash_tx_doc_number, \
        ct.transaction_date AS cash_tx_date, \
        ct.status AS cash_tx_status, \
        ct.description AS cash_tx_description, \
        ct.counterparty AS cash_tx_counterparty, \
        tc.name AS cash_tx_category_name \
    FROM cashier_deposit_items cdi \
    LEFT JOIN student_payments sp ON sp.id = cdi.payment_id \
    LEFT JOIN LATERAL ( \
        SELECT sb.payer_name_snapshot, sb.payer_code_snapshot \
        FROM student_payment_allocations spa \
        JOIN student_bills sb ON sb.id = spa.bill_id \
        WHERE spa.payment_id = sp.id \
        ORDER BY spa.created_at ASC, spa.id ASC \
        LIMIT 1 \
    ) first_bill ON sp.id IS NOT NULL \
    LEFT JOIN student_savings_transactions sst ON sst.id = cdi.savings_transaction_id \
    LEFT JOIN student_savings_accounts ssa ON ssa.id = sst.savings_account_id \
    LEFT JOIN cash_transactions ct ON ct.id = cdi.cash_transaction_id \
    LEFT JOIN transaction_categories tc ON tc.id = ct.category_id \
    WHERE cdi.deposit_id = ANY($1) \
    ORDER BY cdi.created_at ASC, cdi.id ASC";

pub(in crate::modules::cashier_deposits) struct ListUnremittedFilter {
    pub source_type: Option<CashierDepositSourceType>,
    pub received_by_id: Option<Uuid>,
    pub cash_account_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search_pattern: Option<String>,
    pub savings_search_user_ids: Option<Vec<Uuid>>,
}

pub(in crate::modules::cashier_deposits) struct ListDepositsFilter {
    pub limit: i64,
    pub offset: i64,
    pub status: Option<CashierDepositStatus>,
    pub submitted_by_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search_pattern: Option<String>,
}

pub(in crate::modules::cashier_deposits) struct DepositItemRepoInput {
    pub id: Uuid,
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub amount: i64,
}

pub(in crate::modules::cashier_deposits) struct CreateDepositRepoInput {
    pub id: Uuid,
    pub deposit_number: String,
    pub deposit_date: Date,
    pub submitted_by_id: Uuid,
    pub total_amount: i64,
    pub note: Option<String>,
    pub items: Vec<DepositItemRepoInput>,
}

pub(in crate::modules::cashier_deposits) struct UpdateDepositRepoInput {
    pub id: Uuid,
    pub deposit_date: Date,
    pub total_amount: i64,
    pub note: Option<String>,
    pub items: Vec<DepositItemRepoInput>,
}

#[derive(FromRow)]
pub(super) struct DepositDbRow {
    pub id: Uuid,
    pub deposit_number: String,
    pub deposit_date: jiff_sqlx::Date,
    pub submitted_by_id: Uuid,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub received_by_id: Option<Uuid>,
    pub received_at: Option<jiff_sqlx::Timestamp>,
    pub total_amount: i64,
    pub status: String,
    pub note: Option<String>,
    pub rejection_reason: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl DepositDbRow {
    pub(super) fn into_row(
        self,
        items: Vec<CashierDepositItemRow>,
    ) -> Result<CashierDepositRow, AppError> {
        let status: CashierDepositStatus = self
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid deposit status: {err}")))?;
        Ok(CashierDepositRow {
            id: self.id,
            deposit_number: self.deposit_number,
            deposit_date: self.deposit_date.to_jiff(),
            submitted_by_id: self.submitted_by_id,
            submitted_at: self.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            received_by_id: self.received_by_id,
            received_at: self.received_at.map(jiff_sqlx::Timestamp::to_jiff),
            total_amount: self.total_amount,
            status,
            note: self.note,
            rejection_reason: self.rejection_reason,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            items,
        })
    }
}

#[derive(FromRow)]
pub(super) struct DepositItemJoinRow {
    pub id: Uuid,
    pub deposit_id: Uuid,
    pub source_type: String,
    pub payment_id: Option<Uuid>,
    pub savings_transaction_id: Option<Uuid>,
    pub cash_transaction_id: Option<Uuid>,
    pub amount: i64,
    pub is_active: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub payment_receipt_number: Option<String>,
    pub payment_date: Option<jiff_sqlx::Date>,
    pub payment_payer_user_id: Option<Uuid>,
    pub payment_status: Option<String>,
    pub payment_payer_name: Option<String>,
    pub payment_payer_code: Option<String>,
    pub savings_slip_number: Option<String>,
    pub savings_date: Option<jiff_sqlx::Date>,
    pub savings_status: Option<String>,
    pub savings_note: Option<String>,
    pub savings_user_id: Option<Uuid>,
    pub cash_tx_doc_number: Option<String>,
    pub cash_tx_date: Option<jiff_sqlx::Date>,
    pub cash_tx_status: Option<String>,
    pub cash_tx_description: Option<String>,
    pub cash_tx_counterparty: Option<String>,
    pub cash_tx_category_name: Option<String>,
}
