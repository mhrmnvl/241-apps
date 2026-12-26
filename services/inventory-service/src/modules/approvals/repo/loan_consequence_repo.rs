use service_kit::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

#[derive(FromRow)]
pub(in crate::modules::approvals) struct LockedLoan {
    pub id: Uuid,
    pub loan_number: String,
    pub requester_id: Uuid,
}

#[derive(FromRow)]
pub(in crate::modules::approvals) struct LoanRequest {
    pub requester_id: Uuid,
    pub workflow_instance_id: Option<Uuid>,
}

#[derive(FromRow)]
struct LockedUnitStatus {
    id: Uuid,
    status_id: Uuid,
}

pub(in crate::modules::approvals) struct LoanConsequenceParams<'a> {
    pub loan_id: Uuid,
    pub loan_status_id: Uuid,
    pub unit_status_id: Uuid,
    pub tx_type_id: Uuid,
    pub operation_id: Uuid,
    pub caller_id: Uuid,
    pub note: &'a str,
}

pub(in crate::modules::approvals) async fn find_loan_request(
    conn: &mut PgConnection,
    loan_id: Uuid,
) -> Result<Option<LoanRequest>, AppError> {
    let row: Option<LoanRequest> = sqlx::query_as(
        "SELECT requester_id, workflow_instance_id FROM inventory_loans WHERE id = $1",
    )
    .bind(loan_id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

pub(in crate::modules::approvals) async fn lock_loan(
    conn: &mut PgConnection,
    loan_id: Uuid,
) -> Result<Option<LockedLoan>, AppError> {
    let row: Option<LockedLoan> = sqlx::query_as(
        "SELECT id, loan_number, requester_id FROM inventory_loans WHERE id = $1 FOR UPDATE",
    )
    .bind(loan_id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

async fn update_loan_and_lock_units(
    conn: &mut PgConnection,
    loan_id: Uuid,
    loan_status_id: Uuid,
) -> Result<Vec<LockedUnitStatus>, AppError> {
    sqlx::query("UPDATE inventory_loans SET status_id = $2, updated_at = now() WHERE id = $1")
        .bind(loan_id)
        .bind(loan_status_id)
        .execute(&mut *conn)
        .await?;

    let rows: Vec<LockedUnitStatus> = sqlx::query_as(
        "SELECT u.id, u.status_id
         FROM inventory_asset_units u
         JOIN inventory_loan_items li ON li.unit_id = u.id
         WHERE li.loan_id = $1 AND u.deleted_at IS NULL
         ORDER BY u.id ASC
         FOR UPDATE OF u",
    )
    .bind(loan_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::approvals) async fn apply_loan_consequence(
    conn: &mut PgConnection,
    params: &LoanConsequenceParams<'_>,
) -> Result<(), AppError> {
    let locked_units =
        update_loan_and_lock_units(&mut *conn, params.loan_id, params.loan_status_id).await?;
    if locked_units.is_empty() {
        return Ok(());
    }
    let unit_ids: Vec<Uuid> = locked_units.iter().map(|u| u.id).collect();
    sqlx::query(
        "UPDATE inventory_asset_units
         SET status_id = $2, version = version + 1, updated_at = now()
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(&unit_ids)
    .bind(params.unit_status_id)
    .execute(&mut *conn)
    .await?;

    let op_keys: Vec<String> = locked_units
        .iter()
        .map(|u| format!("{}:{}", params.operation_id, u.id))
        .collect();
    let prev_ids: Vec<Uuid> = locked_units.iter().map(|u| u.status_id).collect();
    let tx_ids = vec![params.tx_type_id; locked_units.len()];
    let new_ids = vec![params.unit_status_id; locked_units.len()];
    let notes = vec![params.note; locked_units.len()];
    let actors = vec![params.caller_id; locked_units.len()];

    sqlx::query(
        "INSERT INTO inventory_histories (
             operation_key, unit_id, transaction_type_id,
             previous_status_id, new_status_id, note, changed_by_id
         )
         SELECT * FROM UNNEST(
             $1::varchar[], $2::uuid[], $3::uuid[],
             $4::uuid[], $5::uuid[], $6::text[], $7::uuid[]
         )",
    )
    .bind(&op_keys)
    .bind(&unit_ids)
    .bind(&tx_ids)
    .bind(&prev_ids)
    .bind(&new_ids)
    .bind(&notes)
    .bind(&actors)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
