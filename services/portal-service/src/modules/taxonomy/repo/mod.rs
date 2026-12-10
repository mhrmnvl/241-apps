pub(crate) mod categories;
pub(crate) mod tags;

use platform_core::error::AppError;

pub(crate) fn map_slug_conflict(err: sqlx::Error, message: &str) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG", message);
    }
    AppError::from(err)
}
