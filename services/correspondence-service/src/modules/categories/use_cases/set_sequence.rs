use chrono::Datelike;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use serde_json::json;
use uuid::Uuid;

use crate::modules::categories::domain::{CategorySequenceResponse, SetCategorySequenceInput};
use crate::modules::categories::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    category_id: Uuid,
    input: SetCategorySequenceInput,
) -> Result<CategorySequenceResponse, AppError> {
    let default_year = today_jakarta(state.tz).year();
    let (year, last_number) = input.validate(default_year)?;
    let (category_code, updated) =
        repo::set_sequence(&state.pool, category_id, year, last_number).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-categories.set-sequence".to_owned(),
            resource: "letter_sequence_counter".to_owned(),
            resource_id: Some(category_id.to_string()),
            metadata: Some(json!({
                "categoryCode": category_code,
                "year": updated.year,
                "lastNumber": updated.last_number,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
