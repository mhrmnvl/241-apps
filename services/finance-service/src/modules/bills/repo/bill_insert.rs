use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::reader::find_by_id_on_conn;
use super::{CreateBillInitialAdjustmentRepoInput, CreateBillItemRepoInput, CreateBillRepoInput};
use crate::modules::bills::domain::BillRow;

pub(in crate::modules::bills) async fn insert_bill_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateBillRepoInput,
) -> Result<BillRow, AppError> {
    insert_bill_header_tx(tx, input).await?;
    let base_time = Timestamp::now();
    insert_bill_items_tx(tx, input.id, &input.items, base_time).await?;
    insert_bill_adjustments_tx(tx, input.id, &input.adjustments, base_time).await?;
    find_by_id_on_conn(&mut *tx, input.id)
        .await?
        .ok_or_else(|| AppError::internal("inserted bill missing"))
}

async fn insert_bill_header_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateBillRepoInput,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO student_bills \
            (id, bill_number, payer_user_id, payer_kind, payer_name_snapshot, \
             payer_code_snapshot, admission_application_id, student_id, academic_year_id, \
             semester_id, period_year, period_month, issue_date, due_date, is_opening_balance, \
             fee_package_id, total_amount, waived_amount, written_off_amount, paid_amount, \
             status, max_installment_semesters, note, issue_journal_entry_id, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, \
                 $16, $17, $18, 0, 0, $19, $20, $21, $22, $23)",
    )
    .bind(input.id)
    .bind(&input.bill_number)
    .bind(input.payer_user_id)
    .bind(input.payer_kind.as_str())
    .bind(&input.payer_name_snapshot)
    .bind(&input.payer_code_snapshot)
    .bind(input.admission_application_id)
    .bind(input.student_id)
    .bind(input.academic_year_id)
    .bind(input.semester_id)
    .bind(input.period_year)
    .bind(input.period_month)
    .bind(jiff_sqlx::Date::from(input.issue_date))
    .bind((input.due_date).map(jiff_sqlx::Date::from))
    .bind(input.is_opening_balance)
    .bind(input.fee_package_id)
    .bind(input.total_amount)
    .bind(input.waived_amount)
    .bind(input.status.as_str())
    .bind(input.max_installment_semesters)
    .bind(input.note.as_deref())
    .bind(input.issue_journal_entry_id)
    .bind(input.created_by)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn insert_bill_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    items: &[CreateBillItemRepoInput],
    base_time: Timestamp,
) -> Result<(), AppError> {
    for (idx, item) in items.iter().enumerate() {
        let offset = i64::try_from(idx).unwrap_or(0);
        let item_created = base_time + SignedDuration::from_millis(offset);
        sqlx::query(
            "INSERT INTO student_bill_items \
                (id, bill_id, payer_user_id, fee_type_id, fund_id, category_id, \
                 receivable_coa_id, revenue_coa_id, description, period_year, period_month, \
                 amount, waived_amount, written_off_amount, paid_amount, is_voided, \
                 created_at, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, 0, 0, false, $14, $14)",
        )
        .bind(item.id)
        .bind(bill_id)
        .bind(item.payer_user_id)
        .bind(item.fee_type_id)
        .bind(item.fund_id)
        .bind(item.category_id)
        .bind(item.receivable_coa_id)
        .bind(item.revenue_coa_id)
        .bind(&item.description)
        .bind(item.period_year)
        .bind(item.period_month)
        .bind(item.amount)
        .bind(item.waived_amount)
        .bind(jiff_sqlx::Timestamp::from(item_created))
        .execute(&mut **tx)
        .await
        .map_err(map_monthly_unique_error)?;
    }
    Ok(())
}

async fn insert_bill_adjustments_tx(
    tx: &mut Transaction<'_, Postgres>,
    bill_id: Uuid,
    adjustments: &[CreateBillInitialAdjustmentRepoInput],
    base_time: Timestamp,
) -> Result<(), AppError> {
    for (idx, adj) in adjustments.iter().enumerate() {
        let offset = i64::try_from(idx).unwrap_or(0);
        let adj_created = base_time + SignedDuration::from_millis(offset);
        sqlx::query(
            "INSERT INTO student_bill_adjustments \
                (id, bill_id, bill_item_id, kind, amount, reason, approved_by, \
                 journal_entry_id, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(adj.id)
        .bind(bill_id)
        .bind(adj.bill_item_id)
        .bind(adj.kind.as_str())
        .bind(adj.amount)
        .bind(&adj.reason)
        .bind(adj.approved_by)
        .bind(adj.journal_entry_id)
        .bind(jiff_sqlx::Timestamp::from(adj_created))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

fn map_monthly_unique_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && db_err.constraint() == Some("student_bill_items_monthly_unique")
    {
        return AppError::Conflict {
            code: None,
            message: "Tagihan untuk pembayar, jenis biaya, dan periode ini sudah ada".to_owned(),
        };
    }
    AppError::from(err)
}
