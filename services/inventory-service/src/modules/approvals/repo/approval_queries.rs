use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::{ApprovalLogRow, workflow_repo};
use crate::modules::approvals::domain::{
    ApprovalLogDto, PendingApprovalDto, PendingApprovalLoanDetailsDto,
    PendingApprovalLoanItemAssetDto, PendingApprovalLoanItemDto, PendingApprovalLoanItemUnitDto,
};

#[derive(FromRow)]
struct PendingInstanceRow {
    id: Uuid,
    workflow_id: Uuid,
    reference_id: Uuid,
    status_id: Uuid,
    current_step_sequence: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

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

async fn fetch_logs_by_instances(
    conn: &mut PgConnection,
    instance_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ApprovalLogDto>>, AppError> {
    if instance_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<ApprovalLogRow> = sqlx::query_as(
        "SELECT id, instance_id, step_sequence, approver_id, action_id, note,
                consequence_type, consequence_status, consequence_error,
                consequence_updated_at, created_at
         FROM approval_logs
         WHERE instance_id = ANY($1)
         ORDER BY step_sequence ASC, created_at ASC, id ASC",
    )
    .bind(instance_ids)
    .fetch_all(conn)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<ApprovalLogDto>> = HashMap::new();
    for row in rows {
        let dto = row.into_dto()?;
        grouped.entry(dto.instance_id).or_default().push(dto);
    }
    Ok(grouped)
}

async fn fetch_loan_details_map(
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

async fn fetch_pending_rows(
    conn: &mut PgConnection,
    loan_pending_id: Uuid,
    role_code: Option<&str>,
) -> Result<Vec<PendingInstanceRow>, AppError> {
    let rows: Vec<PendingInstanceRow> = sqlx::query_as(
        "SELECT ai.id, ai.workflow_id, ai.reference_id, ai.status_id,
                ai.current_step_sequence, ai.created_at, ai.updated_at
         FROM approval_instances ai
         WHERE ai.status_id = $1
           AND ($2::text IS NULL OR EXISTS (
               SELECT 1 FROM approval_steps st
               WHERE st.workflow_id = ai.workflow_id
                 AND st.step_sequence = ai.current_step_sequence
                 AND st.approver_role_code = $2
           ))
         ORDER BY ai.created_at DESC, ai.id ASC",
    )
    .bind(loan_pending_id)
    .bind(role_code)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::approvals) async fn list_pending_approvals(
    conn: &mut PgConnection,
    loan_pending_id: Uuid,
    role_code: Option<&str>,
) -> Result<Vec<PendingApprovalDto>, AppError> {
    let instances = fetch_pending_rows(&mut *conn, loan_pending_id, role_code).await?;
    if instances.is_empty() {
        return Ok(Vec::new());
    }
    let wf_ids: Vec<Uuid> = HashSet::<Uuid>::from_iter(instances.iter().map(|i| i.workflow_id))
        .into_iter()
        .collect();
    let workflows = workflow_repo::fetch_workflows_by_ids(&mut *conn, &wf_ids).await?;
    let inst_ids: Vec<Uuid> = instances.iter().map(|i| i.id).collect();
    let mut logs_map = fetch_logs_by_instances(&mut *conn, &inst_ids).await?;
    let loan_ids: Vec<Uuid> = HashSet::<Uuid>::from_iter(
        instances
            .iter()
            .filter(|i| {
                workflows
                    .get(&i.workflow_id)
                    .is_some_and(|w| w.target_entity == "InventoryLoan")
            })
            .map(|i| i.reference_id),
    )
    .into_iter()
    .collect();
    let details_map = fetch_loan_details_map(conn, &loan_ids).await?;

    Ok(instances
        .into_iter()
        .map(|inst| {
            let workflow = workflows.get(&inst.workflow_id).cloned();
            let details = workflow
                .as_ref()
                .filter(|w| w.target_entity == "InventoryLoan")
                .and_then(|_| details_map.get(&inst.reference_id).cloned());
            PendingApprovalDto {
                id: inst.id,
                workflow_id: inst.workflow_id,
                reference_id: inst.reference_id,
                status_id: inst.status_id,
                current_step_sequence: inst.current_step_sequence,
                created_at: inst.created_at.to_jiff(),
                updated_at: inst.updated_at.to_jiff(),
                workflow,
                logs: logs_map.remove(&inst.id).unwrap_or_default(),
                details,
            }
        })
        .collect())
}
