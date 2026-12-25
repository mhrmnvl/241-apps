use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::approvals::domain::{
    PendingApprovalLoanDetailsDto, PendingApprovalLoanItemAssetDto, PendingApprovalLoanItemDto,
    PendingApprovalLoanItemUnitDto,
};

#[derive(FromRow)]
struct LoanItemJoinedRow {
    id: Uuid,
    loan_id: Uuid,
    unit_id: Uuid,
    unit_number: Option<String>,
    asset_id: Option<Uuid>,
    asset_name: Option<String>,
}

fn assemble_loan_item(row: LoanItemJoinedRow) -> PendingApprovalLoanItemDto {
    let asset = row
        .asset_id
        .zip(row.asset_name)
        .map(|(id, name)| PendingApprovalLoanItemAssetDto { id, name });
    let unit = row
        .unit_number
        .map(|unit_number| PendingApprovalLoanItemUnitDto {
            id: row.unit_id,
            unit_number,
            asset,
        });
    PendingApprovalLoanItemDto {
        id: row.id,
        unit_id: row.unit_id,
        unit,
    }
}

pub(super) async fn fetch_loan_details_map(
    conn: &mut PgConnection,
    loan_ids: &[Uuid],
) -> Result<HashMap<Uuid, PendingApprovalLoanDetailsDto>, AppError> {
    if loan_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let headers: Vec<(Uuid, String, String, jiff_sqlx::Date)> = sqlx::query_as(
        "SELECT id, loan_number, purpose, expected_return_date
         FROM inventory_loans WHERE id = ANY($1)",
    )
    .bind(loan_ids)
    .fetch_all(&mut *conn)
    .await?;

    let item_rows: Vec<LoanItemJoinedRow> = sqlx::query_as(
        "SELECT li.id, li.loan_id, li.unit_id, u.unit_number,
                a.id AS asset_id, a.name AS asset_name
         FROM inventory_loan_items li
         LEFT JOIN inventory_asset_units u ON u.id = li.unit_id AND u.deleted_at IS NULL
         LEFT JOIN inventory_assets a ON a.id = u.asset_id AND a.deleted_at IS NULL
         WHERE li.loan_id = ANY($1)
         ORDER BY li.id ASC",
    )
    .bind(loan_ids)
    .fetch_all(&mut *conn)
    .await?;

    let mut items_by_loan: HashMap<Uuid, Vec<PendingApprovalLoanItemDto>> = HashMap::new();
    for row in item_rows {
        let loan_id = row.loan_id;
        items_by_loan
            .entry(loan_id)
            .or_default()
            .push(assemble_loan_item(row));
    }
    Ok(headers
        .into_iter()
        .map(|(id, loan_number, purpose, expected_return_date)| {
            let items = items_by_loan.remove(&id).unwrap_or_default();
            (
                id,
                PendingApprovalLoanDetailsDto {
                    id,
                    loan_number,
                    purpose,
                    expected_return_date: expected_return_date.to_jiff(),
                    items,
                },
            )
        })
        .collect())
}
