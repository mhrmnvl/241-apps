use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;

use crate::modules::approvals::domain::{
    ApprovalWorkflowDto, CreateWorkflowStepInput, validate_workflow_steps,
};
use crate::modules::approvals::repo;
use crate::modules::reference_data::domain::{optional_trimmed_len, require_trimmed_len};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkflowInput {
    pub name: String,
    pub target_entity: String,
    pub description: Option<String>,
    pub steps: Vec<CreateWorkflowStepInput>,
}

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
    input: CreateWorkflowInput,
) -> Result<ApprovalWorkflowDto, AppError> {
    let name = require_trimmed_len("Nama alur persetujuan", &input.name, 100)?;
    let target_entity = require_trimmed_len("Entitas target", &input.target_entity, 100)?;
    let description = optional_trimmed_len("Deskripsi", input.description, None)?;
    let steps = validate_workflow_steps(&input.steps)?;

    let mut tx = pool.begin().await?;
    repo::workflow_repo::deactivate_active_workflows(&mut tx, &target_entity).await?;
    let dto = repo::workflow_repo::insert_workflow_with_steps(
        &mut tx,
        &name,
        &target_entity,
        description.as_deref(),
        &steps,
    )
    .await?;
    tx.commit().await?;
    Ok(dto)
}
