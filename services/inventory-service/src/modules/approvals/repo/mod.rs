pub(super) mod approval_commands;
pub(super) mod approval_queries;
pub(super) mod loan_consequence_repo;
mod pending_loan_details;
pub(super) mod workflow_repo;

use platform_core::error::AppError;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::approvals::domain::{
    ApprovalConsequenceStatus, ApprovalConsequenceType, ApprovalLogDto,
};
use crate::modules::reference_data::domain::InventoryStatusKey;

#[derive(FromRow)]
pub(super) struct ApprovalLogRow {
    id: Uuid,
    instance_id: Uuid,
    step_sequence: i32,
    approver_id: Uuid,
    action_id: Uuid,
    note: Option<String>,
    consequence_type: String,
    consequence_status: String,
    consequence_error: Option<String>,
    consequence_updated_at: jiff_sqlx::Timestamp,
    created_at: jiff_sqlx::Timestamp,
}

impl ApprovalLogRow {
    pub(super) fn into_dto(self) -> Result<ApprovalLogDto, AppError> {
        Ok(ApprovalLogDto {
            id: self.id,
            instance_id: self.instance_id,
            step_sequence: self.step_sequence,
            approver_id: self.approver_id,
            action_id: self.action_id,
            note: self.note,
            consequence_type: ApprovalConsequenceType::from_db(&self.consequence_type)?,
            consequence_status: ApprovalConsequenceStatus::from_db(&self.consequence_status)?,
            consequence_error: self.consequence_error,
            consequence_updated_at: self.consequence_updated_at.to_jiff(),
            created_at: self.created_at.to_jiff(),
        })
    }
}

pub(in crate::modules::approvals) async fn fetch_system_status_id(
    conn: &mut PgConnection,
    key: InventoryStatusKey,
) -> Result<Uuid, AppError> {
    let db_key = key.as_db();
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM inventory_statuses WHERE system_key = $1")
            .bind(db_key)
            .fetch_optional(conn)
            .await?;
    id.ok_or_else(|| AppError::internal(format!("missing system status: {db_key}")))
}

pub(in crate::modules::approvals) async fn fetch_transaction_type_id(
    conn: &mut PgConnection,
    code: &str,
) -> Result<Uuid, AppError> {
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM inventory_transaction_types WHERE code = $1")
            .bind(code)
            .fetch_optional(conn)
            .await?;
    id.ok_or_else(|| AppError::internal(format!("missing transaction type: {code}")))
}
