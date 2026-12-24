use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::settings::domain::{CorrespondenceSetting, UpdateSettingInput};
use crate::modules::settings::repo;
use crate::modules::settings::use_cases::get_setting;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    actor_id: Uuid,
    input: UpdateSettingInput,
) -> Result<CorrespondenceSetting, AppError> {
    let validated = input.validate()?;
    let _ = get_setting::execute(state).await?;
    let school = state.identity_lookup.required_school_profile().await?;
    let updated = repo::update_default(&state.pool, &validated, actor_id)
        .await?
        .with_school(school);
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-settings.update".to_owned(),
            resource: "correspondence_setting".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "institutionCode": updated.institution_code,
                "defaultCity": updated.default_city,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(updated)
}
