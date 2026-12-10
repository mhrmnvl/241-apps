use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::dashboard::domain::{
    DashboardBillItemRecapRow, DashboardOpenPayerReceivableRow,
};
use crate::shared::enums::PayerKind;

#[derive(FromRow)]
struct OpenBillDbRow {
    payer_user_id: Uuid,
    payer_kind: String,
    remaining_amount: i64,
}

#[derive(FromRow)]
struct BillItemRecapDbRow {
    payer_user_id: Uuid,
    payer_kind: String,
    fee_type_id: Uuid,
    fee_type_code: String,
    fee_type_name: String,
    fund_code: String,
    net_billed: i64,
    paid_amount: i64,
}

pub(in crate::modules::dashboard) async fn get_open_receivables_by_payer(
    pool: &PgPool,
) -> Result<Vec<DashboardOpenPayerReceivableRow>, AppError> {
    let rows: Vec<OpenBillDbRow> = sqlx::query_as(
        "SELECT payer_user_id, payer_kind, \
                (total_amount - waived_amount - written_off_amount - paid_amount)::BIGINT \
                    AS remaining_amount \
         FROM student_bills \
         WHERE status IN ('OPEN', 'PARTIAL') \
           AND (total_amount - waived_amount - written_off_amount - paid_amount) > 0",
    )
    .fetch_all(pool)
    .await?;

    let mut by_payer: HashMap<Uuid, DashboardOpenPayerReceivableRow> = HashMap::new();
    for row in rows {
        let payer_kind: PayerKind = row
            .payer_kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid payer kind: {err}")))?;
        by_payer
            .entry(row.payer_user_id)
            .and_modify(|existing| {
                existing.remaining_amount = existing
                    .remaining_amount
                    .saturating_add(row.remaining_amount);
            })
            .or_insert(DashboardOpenPayerReceivableRow {
                payer_user_id: row.payer_user_id,
                payer_kind,
                remaining_amount: row.remaining_amount,
            });
    }
    Ok(by_payer.into_values().collect())
}

pub(in crate::modules::dashboard) async fn get_bill_item_recap_rows(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<DashboardBillItemRecapRow>, AppError> {
    let rows: Vec<BillItemRecapDbRow> = sqlx::query_as(
        "SELECT sbi.payer_user_id, sb.payer_kind, sbi.fee_type_id, \
                ft.code AS fee_type_code, ft.name AS fee_type_name, \
                f.code AS fund_code, \
                GREATEST(sbi.amount - sbi.waived_amount - sbi.written_off_amount, 0)::BIGINT \
                    AS net_billed, \
                sbi.paid_amount \
         FROM student_bill_items sbi \
         JOIN student_bills sb ON sb.id = sbi.bill_id \
         JOIN fee_types ft ON ft.id = sbi.fee_type_id \
         JOIN funds f ON f.id = sbi.fund_id \
         WHERE sbi.is_voided = false \
           AND sb.status <> 'VOIDED' \
           AND ($1::uuid IS NULL OR sb.academic_year_id = $1)",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            let payer_kind: PayerKind = row
                .payer_kind
                .parse()
                .map_err(|err| AppError::internal(format!("invalid payer kind: {err}")))?;
            Ok(DashboardBillItemRecapRow {
                payer_user_id: row.payer_user_id,
                payer_kind,
                fee_type_id: row.fee_type_id,
                fee_type_code: row.fee_type_code,
                fee_type_name: row.fee_type_name,
                fund_code: row.fund_code,
                billed_amount: row.net_billed,
                paid_amount: row.paid_amount,
            })
        })
        .collect()
}
