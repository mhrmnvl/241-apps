use std::collections::HashMap;

use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::clearance::domain::{BorrowerClearance, evaluate_clearance};

#[derive(FromRow)]
struct LoanAggRow {
    borrower_user_id: Uuid,
    active_count: i64,
    overdue_count: i64,
}

#[derive(FromRow)]
struct FineAggRow {
    borrower_user_id: Uuid,
    unpaid_count: i64,
    unpaid_total: i64,
}

pub(super) async fn check_many(
    pool: &PgPool,
    user_ids: &[Uuid],
    today: Date,
) -> Result<HashMap<Uuid, BorrowerClearance>, AppError> {
    if user_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let loan_rows: Vec<LoanAggRow> = sqlx::query_as(
        "SELECT borrower_user_id,
                COUNT(*) AS active_count,
                COUNT(*) FILTER (WHERE due_date < $2) AS overdue_count
         FROM book_loans
         WHERE borrower_user_id = ANY($1) AND status = 'ACTIVE'
         GROUP BY borrower_user_id",
    )
    .bind(user_ids)
    .bind(today.to_sqlx())
    .fetch_all(pool)
    .await?;

    let fine_rows: Vec<FineAggRow> = sqlx::query_as(
        "SELECT borrower_user_id,
                COUNT(*) AS unpaid_count,
                COALESCE(SUM(amount_rupiah), 0)::BIGINT AS unpaid_total
         FROM loan_fines
         WHERE borrower_user_id = ANY($1) AND status = 'UNPAID'
         GROUP BY borrower_user_id",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;

    let loans_by_user: HashMap<Uuid, (i64, i64)> = loan_rows
        .into_iter()
        .map(|row| (row.borrower_user_id, (row.active_count, row.overdue_count)))
        .collect();
    let fines_by_user: HashMap<Uuid, (i64, i64)> = fine_rows
        .into_iter()
        .map(|row| (row.borrower_user_id, (row.unpaid_count, row.unpaid_total)))
        .collect();

    let mut result = HashMap::with_capacity(user_ids.len());
    for &uid in user_ids {
        let (active, overdue) = loans_by_user.get(&uid).copied().unwrap_or((0, 0));
        let (unpaid_count, unpaid_total) = fines_by_user.get(&uid).copied().unwrap_or((0, 0));
        result.insert(
            uid,
            evaluate_clearance(uid, active, overdue, unpaid_count, unpaid_total),
        );
    }
    Ok(result)
}
