use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::stage2_bill_rows::{BillDbRow, BillItemDbRow, map_bill, map_item};
use crate::modules::bills::{BillItemRow, BillRow};
use crate::shared::enums::PayerKind;

pub(in crate::modules::reports) struct UnpaidBillsFilter {
    pub payer_kind: Option<PayerKind>,
    pub fund_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub overdue_only: bool,
    pub as_of_date: Date,
    pub search_pattern: Option<String>,
}

const UNPAID_BILLS_SQL: &str = "SELECT sb.id, sb.bill_number, sb.payer_user_id, sb.payer_kind, \
        sb.payer_name_snapshot, sb.payer_code_snapshot, sb.admission_application_id, \
        sb.student_id, sb.academic_year_id, sb.semester_id, sb.period_year, \
        sb.period_month, sb.issue_date, sb.due_date, sb.is_opening_balance, \
        sb.fee_package_id, sb.total_amount, sb.waived_amount, sb.written_off_amount, \
        sb.paid_amount, sb.status, sb.max_installment_semesters, sb.note, \
        sb.void_reason, sb.voided_by_id, sb.voided_at, sb.issue_journal_entry_id, sb.created_by_id, \
        sb.created_at, sb.updated_at \
 FROM student_bills sb \
 WHERE sb.status IN ('OPEN', 'PARTIAL') \
   AND ($1::text IS NULL OR sb.payer_kind = $1) \
   AND ($2::uuid IS NULL OR EXISTS ( \
       SELECT 1 FROM student_bill_items sbi \
       WHERE sbi.bill_id = sb.id AND sbi.fund_id = $2 \
   )) \
   AND ($3::uuid IS NULL OR sb.academic_year_id = $3) \
   AND ($4::uuid IS NULL OR sb.semester_id = $4) \
   AND ($5::bool IS NOT TRUE OR (sb.due_date IS NOT NULL AND sb.due_date < $6)) \
   AND ($7::text IS NULL OR sb.bill_number ILIKE $7 ESCAPE '\\' \
        OR sb.payer_name_snapshot ILIKE $7 ESCAPE '\\' \
        OR sb.payer_code_snapshot ILIKE $7 ESCAPE '\\' \
        OR COALESCE(sb.note, '') ILIKE $7 ESCAPE '\\') \
 ORDER BY sb.issue_date ASC, sb.created_at ASC, sb.id ASC";

const BILL_ITEMS_SQL: &str = "SELECT id, bill_id, payer_user_id, fee_type_id, fund_id, \
        category_id, receivable_coa_id, revenue_coa_id, description, period_year, \
        period_month, amount, waived_amount, written_off_amount, paid_amount, \
        is_voided, created_at, updated_at \
 FROM student_bill_items \
 WHERE bill_id = ANY($1) \
 ORDER BY created_at ASC, id ASC";

pub(in crate::modules::reports) async fn read_unpaid_bills(
    pool: &PgPool,
    filter: &UnpaidBillsFilter,
) -> Result<Vec<BillRow>, AppError> {
    let payer_kind = filter.payer_kind.map(PayerKind::as_str);
    let bills: Vec<BillDbRow> = sqlx::query_as(UNPAID_BILLS_SQL)
        .bind(payer_kind)
        .bind(filter.fund_id)
        .bind(filter.academic_year_id)
        .bind(filter.semester_id)
        .bind(filter.overdue_only)
        .bind(jiff_sqlx::Date::from(filter.as_of_date))
        .bind(filter.search_pattern.as_deref())
        .fetch_all(pool)
        .await?;
    if bills.is_empty() {
        return Ok(Vec::new());
    }
    let bill_ids: Vec<Uuid> = bills.iter().map(|b| b.id).collect();
    let raw_items: Vec<BillItemDbRow> = sqlx::query_as(BILL_ITEMS_SQL)
        .bind(&bill_ids)
        .fetch_all(pool)
        .await?;
    let mut items_by_bill: HashMap<Uuid, Vec<BillItemRow>> = HashMap::new();
    for item in raw_items {
        items_by_bill
            .entry(item.bill_id)
            .or_default()
            .push(map_item(item));
    }
    bills
        .into_iter()
        .map(|b| {
            let items = items_by_bill.remove(&b.id).unwrap_or_default();
            map_bill(b, items)
        })
        .collect()
}
