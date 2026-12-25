use std::collections::HashMap;

use platform_core::audit_log::audit;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::accounts::domain::ResetPasswordEntryDto;
use crate::modules::accounts::repo::{commands, queries};
use crate::modules::audit_logs::use_cases::ingest::LocalAuditLog;
use crate::shared::password::random_readable_password;
use crate::state::IdentityState;

const MAX_RESET_BATCH: usize = 500;

pub async fn execute(
    state: &IdentityState,
    user_ids: &[Uuid],
    actor_id: Option<Uuid>,
) -> Result<Vec<ResetPasswordEntryDto>, AppError> {
    if user_ids.len() > MAX_RESET_BATCH {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", 500));
    }
    let targets = queries::password_targets(&state.pool, user_ids).await?;
    let mut plain_by_id = HashMap::with_capacity(targets.len());
    let mut updates = Vec::with_capacity(targets.len());
    for (uid, username) in targets {
        let plain = platform_core::password_policy::generate_password(
            Some(&username),
            random_readable_password,
        );
        let hash = state.password.hash(&plain).await?;
        plain_by_id.insert(uid, plain);
        updates.push((uid, hash));
    }

    let applied_rows = commands::reset_passwords_tx(&state.pool, &updates).await?;
    let mut entries = Vec::with_capacity(applied_rows.len());
    for (uid, username) in applied_rows {
        if let Some(password) = plain_by_id.remove(&uid) {
            entries.push(ResetPasswordEntryDto {
                user_id: uid.to_string(),
                username,
                password,
            });
        }
    }

    audit(
        &LocalAuditLog::new(state.pool.clone()),
        actor_id.map(|id| id.to_string()),
        "users.reset-passwords",
        None,
        Some(json!({ "count": entries.len() })),
    )
    .await;
    Ok(entries)
}
