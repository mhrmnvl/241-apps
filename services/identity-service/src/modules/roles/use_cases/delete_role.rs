use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::repo::{commands, queries};

pub async fn execute(pool: &PgPool, role_id: Uuid) -> Result<(), AppError> {
    let role = queries::find_role_row(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role tidak ditemukan"))?;
    if role.is_system || catalog::is_structural_role(&role.code) {
        return Err(AppError::forbidden(format!(
            "Role {} adalah role sistem sehingga tidak dapat dihapus",
            role.code
        )));
    }
    commands::delete_role(pool, role_id).await
}
