use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::pending_loan_details::fetch_loan_details_map;
use super::{ApprovalLogRow, workflow_repo};
use crate::modules::approvals::domain::{ApprovalLogDto, PendingApprovalDto};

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

const PENDING_FROM_WHERE: &str = "
    FROM approval_instances ai
    WHERE ai.status_id = $1
      AND ($2::text IS NULL OR EXISTS (
          SELECT 1 FROM approval_steps st
          WHERE st.workflow_id = ai.workflow_id
            AND st.step_sequence = ai.current_step_sequence
            AND st.approver_role_code = $2
      ))";

async fn fetch_pending_rows(
    conn: &mut PgConnection,
    loan_pending_id: Uuid,
    role_code: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<PendingInstanceRow>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) {PENDING_FROM_WHERE}"
    )))
    .bind(loan_pending_id)
    .bind(role_code)
    .fetch_one(&mut *conn)
    .await?;
    let rows: Vec<PendingInstanceRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT ai.id, ai.workflow_id, ai.reference_id, ai.status_id,
                ai.current_step_sequence, ai.created_at, ai.updated_at
         {PENDING_FROM_WHERE}
         ORDER BY ai.created_at DESC, ai.id ASC
         LIMIT $3 OFFSET $4"
    )))
    .bind(loan_pending_id)
    .bind(role_code)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(conn)
    .await?;
    Ok((rows, total))
}

pub(in crate::modules::approvals) async fn list_pending_approvals(
    conn: &mut PgConnection,
    loan_pending_id: Uuid,
    role_code: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<PendingApprovalDto>, i64), AppError> {
    let (instances, total) =
        fetch_pending_rows(&mut *conn, loan_pending_id, role_code, page).await?;
    if instances.is_empty() {
        return Ok((Vec::new(), total));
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

    let items = instances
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
        .collect();
    Ok((items, total))
}
