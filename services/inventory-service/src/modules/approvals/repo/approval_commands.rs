use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::ApprovalLogRow;
use crate::modules::approvals::domain::{
    ApprovalConsequenceStatus, ApprovalConsequenceType, ApprovalLogDto,
};

#[derive(FromRow)]
pub(in crate::modules::approvals) struct LockedInstance {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub reference_id: Uuid,
    pub current_step_sequence: i32,
    pub status_id: Uuid,
}

pub(in crate::modules::approvals) struct InsertLogParams<'a> {
    pub instance_id: Uuid,
    pub step_sequence: i32,
    pub approver_id: Uuid,
    pub action_id: Uuid,
    pub note: Option<&'a str>,
    pub consequence_type: ApprovalConsequenceType,
    pub consequence_status: ApprovalConsequenceStatus,
}

pub(in crate::modules::approvals) async fn lock_instance(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<LockedInstance>, AppError> {
    let row: Option<LockedInstance> = sqlx::query_as(
        "SELECT id, workflow_id, reference_id, current_step_sequence, status_id
         FROM approval_instances WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

pub(in crate::modules::approvals) async fn step_log_exists(
    conn: &mut PgConnection,
    instance_id: Uuid,
    step_sequence: i32,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM approval_logs WHERE instance_id = $1 AND step_sequence = $2)",
    )
    .bind(instance_id)
    .bind(step_sequence)
    .fetch_one(conn)
    .await?;
    Ok(exists)
}

pub(in crate::modules::approvals) async fn fetch_prior_approvers(
    conn: &mut PgConnection,
    instance_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT approver_id FROM approval_logs WHERE instance_id = $1")
            .bind(instance_id)
            .fetch_all(conn)
            .await?;
    Ok(ids)
}

pub(in crate::modules::approvals) async fn insert_log(
    conn: &mut PgConnection,
    params: &InsertLogParams<'_>,
) -> Result<ApprovalLogDto, AppError> {
    let row: ApprovalLogRow = sqlx::query_as(
        "INSERT INTO approval_logs (
             instance_id, step_sequence, approver_id, action_id, note,
             consequence_type, consequence_status, consequence_error
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, NULL)
         RETURNING id, instance_id, step_sequence, approver_id, action_id, note,
                   consequence_type, consequence_status, consequence_error,
                   consequence_updated_at, created_at",
    )
    .bind(params.instance_id)
    .bind(params.step_sequence)
    .bind(params.approver_id)
    .bind(params.action_id)
    .bind(params.note)
    .bind(params.consequence_type.as_db())
    .bind(params.consequence_status.as_db())
    .fetch_one(conn)
    .await?;
    row.into_dto()
}

pub(in crate::modules::approvals) async fn advance_instance_step(
    conn: &mut PgConnection,
    instance_id: Uuid,
    next_step_sequence: i32,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE approval_instances SET current_step_sequence = $2, updated_at = now() WHERE id = $1",
    )
    .bind(instance_id)
    .bind(next_step_sequence)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::approvals) async fn update_instance_status(
    conn: &mut PgConnection,
    instance_id: Uuid,
    status_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("UPDATE approval_instances SET status_id = $2, updated_at = now() WHERE id = $1")
        .bind(instance_id)
        .bind(status_id)
        .execute(conn)
        .await?;
    Ok(())
}
