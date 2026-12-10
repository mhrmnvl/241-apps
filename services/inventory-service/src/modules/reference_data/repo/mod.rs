pub(super) mod categories;
pub(super) mod conditions;
pub(super) mod funding_sources;
pub(super) mod locations;
pub(super) mod statuses;

use platform_core::error::AppError;

pub(crate) fn map_pg_delete_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23503")
    {
        return AppError::conflict(
            "RESOURCE_IN_USE",
            "Data sedang digunakan dan tidak dapat dihapus",
        );
    }
    AppError::from(err)
}
