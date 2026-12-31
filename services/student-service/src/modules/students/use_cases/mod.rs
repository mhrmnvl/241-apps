pub(crate) mod academic_refs;
pub(crate) mod bulk_import;
pub(crate) mod create;
pub(crate) mod create_with_relations;
pub(crate) mod delete;
pub(crate) mod enrich;
pub(crate) mod enroll;
pub(crate) mod export_students;
pub(crate) mod get;
pub(crate) mod get_me;
pub(crate) mod get_my_classroom;
pub(crate) mod import_accounts;
pub(crate) mod import_template;
pub(crate) mod internal_reads;
pub(crate) mod list;
pub(crate) mod personal_data;
pub(crate) mod resolve_bulk_import;
pub(crate) mod save_nis;
pub(crate) mod toggle_active;
pub(crate) mod update;

use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::students::repo::queries;
use crate::state::StudentState;

pub(crate) async fn ensure_unique_nis_nisn(
    pool: &PgPool,
    nis: Option<&str>,
    nisn: Option<&str>,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(nis_val) = nis.filter(|v| !v.is_empty())
        && let Some(found) = queries::find_id_by_nis(pool, nis_val).await?
        && exclude_id != Some(found)
    {
        return Err(AppError::conflict("STUDENT_NIS_EXISTS").with("nis", nis_val));
    }
    if let Some(nisn_val) = nisn.filter(|v| !v.is_empty())
        && let Some(found) = queries::find_id_by_nisn(pool, nisn_val).await?
        && exclude_id != Some(found)
    {
        return Err(AppError::conflict("STUDENT_NISN_EXISTS").with("nisn", nisn_val));
    }
    Ok(())
}

pub(crate) async fn compensate_provisioned_account(state: &StudentState, user_id: Uuid) {
    if let Err(err) = state.account_provisioning.take_back(user_id).await {
        tracing::error!(
            user_id = %user_id,
            error = %err,
            "failed to take back provisioned student account"
        );
        if let Err(err) = state.account_provisioning.deprovision(user_id).await {
            tracing::error!(
                user_id = %user_id,
                error = %err,
                "failed to compensate provisioned student account"
            );
        }
    }
}
