use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::approvals::domain::{
    ApprovalStepDto, ApprovalWorkflowDto, NormalizedWorkflowStep, RoleUsageDto,
};

#[derive(FromRow)]
struct WorkflowRow {
    id: Uuid,
    name: String,
    target_entity: String,
    description: Option<String>,
    is_active: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct StepRow {
    id: Uuid,
    workflow_id: Uuid,
    step_sequence: i32,
    approver_role_code: String,
    is_mandatory: bool,
    created_at: jiff_sqlx::Timestamp,
}

const WF_COLS: &str = "id, name, target_entity, description, is_active, created_at, updated_at";
const STEP_COLS: &str =
    "id, workflow_id, step_sequence, approver_role_code, is_mandatory, created_at";

impl StepRow {
    fn into_dto(self) -> ApprovalStepDto {
        ApprovalStepDto {
            id: self.id,
            workflow_id: self.workflow_id,
            step_sequence: self.step_sequence,
            approver_role_code: self.approver_role_code,
            is_mandatory: self.is_mandatory,
            created_at: self.created_at.to_jiff(),
        }
    }
}

impl WorkflowRow {
    fn into_dto(self, steps: Vec<ApprovalStepDto>) -> ApprovalWorkflowDto {
        ApprovalWorkflowDto {
            id: self.id,
            name: self.name,
            target_entity: self.target_entity,
            description: self.description,
            is_active: self.is_active,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            steps,
        }
    }
}

async fn hydrate_workflows(
    conn: &mut PgConnection,
    rows: Vec<WorkflowRow>,
) -> Result<Vec<ApprovalWorkflowDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let query = sqlx::AssertSqlSafe(format!(
        "SELECT {STEP_COLS} FROM approval_steps WHERE workflow_id = ANY($1) ORDER BY step_sequence ASC, id ASC"
    ));
    let step_rows: Vec<StepRow> = sqlx::query_as(query).bind(&ids).fetch_all(conn).await?;
    let mut steps_map: HashMap<Uuid, Vec<ApprovalStepDto>> = HashMap::new();
    for row in step_rows {
        steps_map
            .entry(row.workflow_id)
            .or_default()
            .push(row.into_dto());
    }
    Ok(rows
        .into_iter()
        .map(|row| {
            let steps = steps_map.remove(&row.id).unwrap_or_default();
            row.into_dto(steps)
        })
        .collect())
}

pub(in crate::modules::approvals) async fn fetch_workflows_by_ids(
    conn: &mut PgConnection,
    workflow_ids: &[Uuid],
) -> Result<HashMap<Uuid, ApprovalWorkflowDto>, AppError> {
    if workflow_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let query = format!("SELECT {WF_COLS} FROM approval_workflows WHERE id = ANY($1)");
    let rows: Vec<WorkflowRow> = sqlx::query_as(sqlx::AssertSqlSafe(query))
        .bind(workflow_ids)
        .fetch_all(&mut *conn)
        .await?;
    let dtos = hydrate_workflows(conn, rows).await?;
    Ok(dtos.into_iter().map(|dto| (dto.id, dto)).collect())
}

pub(in crate::modules::approvals) async fn list_workflows(
    conn: &mut PgConnection,
) -> Result<Vec<ApprovalWorkflowDto>, AppError> {
    let query = format!("SELECT {WF_COLS} FROM approval_workflows ORDER BY name ASC, id ASC");
    let rows: Vec<WorkflowRow> = sqlx::query_as(sqlx::AssertSqlSafe(query))
        .fetch_all(&mut *conn)
        .await?;
    hydrate_workflows(conn, rows).await
}

pub(in crate::modules::approvals) async fn get_workflow(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<ApprovalWorkflowDto>, AppError> {
    Ok(fetch_workflows_by_ids(conn, &[id]).await?.remove(&id))
}

pub(in crate::modules::approvals) async fn deactivate_active_workflows(
    conn: &mut PgConnection,
    target_entity: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE approval_workflows SET is_active = false, updated_at = now()
         WHERE target_entity = $1 AND is_active = true",
    )
    .bind(target_entity)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::approvals) async fn insert_workflow_with_steps(
    conn: &mut PgConnection,
    name: &str,
    target_entity: &str,
    description: Option<&str>,
    steps: &[NormalizedWorkflowStep],
) -> Result<ApprovalWorkflowDto, AppError> {
    let wf_query = format!(
        "INSERT INTO approval_workflows (name, target_entity, description, is_active)
         VALUES ($1, $2, $3, true) RETURNING {WF_COLS}"
    );
    let wf: WorkflowRow = sqlx::query_as(sqlx::AssertSqlSafe(wf_query))
        .bind(name)
        .bind(target_entity)
        .bind(description)
        .fetch_one(&mut *conn)
        .await?;

    let seqs: Vec<i32> = steps.iter().map(|s| s.step_sequence).collect();
    let codes: Vec<&str> = steps
        .iter()
        .map(|s| s.approver_role_code.as_str())
        .collect();
    let mandatory: Vec<bool> = steps.iter().map(|s| s.is_mandatory).collect();
    let step_query = format!(
        "INSERT INTO approval_steps (workflow_id, step_sequence, approver_role_code, is_mandatory)
         SELECT $1, v.seq, v.role_code, v.is_mandatory
         FROM UNNEST($2::int4[], $3::varchar[], $4::bool[]) AS v(seq, role_code, is_mandatory)
         RETURNING {STEP_COLS}"
    );
    let step_rows: Vec<StepRow> = sqlx::query_as(sqlx::AssertSqlSafe(step_query))
        .bind(wf.id)
        .bind(&seqs)
        .bind(&codes)
        .bind(&mandatory)
        .fetch_all(&mut *conn)
        .await?;

    let mut step_dtos: Vec<ApprovalStepDto> =
        step_rows.into_iter().map(StepRow::into_dto).collect();
    step_dtos.sort_by_key(|s| s.step_sequence);
    Ok(wf.into_dto(step_dtos))
}

pub(in crate::modules::approvals) async fn get_role_usage(
    conn: &mut PgConnection,
) -> Result<Vec<RoleUsageDto>, AppError> {
    let rows: Vec<(String, i64, Vec<String>)> = sqlx::query_as(
        "SELECT s.approver_role_code, COUNT(*)::bigint,
                ARRAY_AGG(DISTINCT w.name ORDER BY w.name ASC)
         FROM approval_steps s
         JOIN approval_workflows w ON w.id = s.workflow_id
         WHERE w.is_active = true
         GROUP BY s.approver_role_code
         ORDER BY s.approver_role_code ASC",
    )
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(role_code, steps, workflows)| RoleUsageDto {
            role_code,
            steps,
            workflows,
        })
        .collect())
}
