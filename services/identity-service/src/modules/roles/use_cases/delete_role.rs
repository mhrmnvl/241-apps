use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::repo::{commands, queries};

pub async fn execute(pool: &PgPool, role_id: Uuid) -> Result<(), AppError> {
    let role = queries::find_role_row(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role not found"))?;
    if role.is_system || catalog::is_structural_role(&role.code) {
        return Err(AppError::forbidden(format!(
            "The {} role cannot be deleted",
            role.code
        )));
    }
    commands::delete_role(pool, role_id).await
}
