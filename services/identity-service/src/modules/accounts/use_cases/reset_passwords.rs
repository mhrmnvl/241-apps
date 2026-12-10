use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::accounts::domain::ResetPasswordEntryDto;
use crate::modules::accounts::repo::commands;
use crate::modules::audit_logs::domain::IngestAuditLogDto;
use crate::modules::audit_logs::use_cases::ingest::record_audit_log;
use crate::shared::password::random_readable_password;
use crate::state::IdentityState;

const MAX_RESET_BATCH: usize = 500;

pub async fn execute(
    state: &IdentityState,
    user_ids: &[Uuid],
) -> Result<Vec<ResetPasswordEntryDto>, AppError> {
    if user_ids.len() > MAX_RESET_BATCH {
        return Err(AppError::bad_request("Maksimal 500 akun per permintaan"));
    }
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return Ok(Vec::new());
    }

    let mut plain_by_id = HashMap::with_capacity(unique.len());
    let mut updates = Vec::with_capacity(unique.len());
    for uid in unique {
        let plain = random_readable_password();
        let hash = state.password.hash(&plain).await?;
        plain_by_id.insert(uid, plain);
        updates.push((uid, hash));
    }

    let applied_rows = commands::reset_passwords_tx(&state.pool, &updates).await?;
    let mut entries = Vec::with_capacity(applied_rows.len());
    for (uid, identifier) in applied_rows {
        if let Some(password) = plain_by_id.remove(&uid) {
            entries.push(ResetPasswordEntryDto {
                user_id: uid.to_string(),
                identifier,
                password,
            });
        }
    }

    let audit = IngestAuditLogDto {
        user_id: None,
        action: "account.passwords.reset".to_owned(),
        resource: "accounts".to_owned(),
        resource_id: None,
        metadata: Some(json!({ "count": entries.len() })),
        ip_address: None,
        user_agent: None,
    };
    record_audit_log(&state.pool, &audit).await?;
    Ok(entries)
}
