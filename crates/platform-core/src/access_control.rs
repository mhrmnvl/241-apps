use crate::auth::AuthenticatedUser;
use crate::error::AppError;

const BREAK_GLASS_ROLE: &str = "SUPER_ADMIN";

fn has_break_glass(user: &AuthenticatedUser) -> bool {
    user.roles.iter().any(|role| role == BREAK_GLASS_ROLE)
}

pub fn assert_permissions(user: &AuthenticatedUser, required: &[&str]) -> Result<(), AppError> {
    if has_break_glass(user) {
        return Ok(());
    }
    let allowed = required
        .iter()
        .all(|code| user.permissions.iter().any(|held| held == code));
    if allowed {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "Anda tidak memiliki izin untuk aksi ini",
        ))
    }
}

pub fn assert_any_permission(user: &AuthenticatedUser, required: &[&str]) -> Result<(), AppError> {
    if has_break_glass(user) {
        return Ok(());
    }
    let allowed = required
        .iter()
        .any(|code| user.permissions.iter().any(|held| held == code));
    if allowed {
        Ok(())
    } else {
        Err(AppError::forbidden(
            "Anda tidak memiliki izin untuk aksi ini",
        ))
    }
}
