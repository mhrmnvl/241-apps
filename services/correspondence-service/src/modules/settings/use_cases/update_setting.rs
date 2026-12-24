use platform_core::audit_log::audit;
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
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-settings.update",
        Some(updated.id.to_string()),
        Some(json!({
            "institutionCode": updated.institution_code,
            "defaultCity": updated.default_city,
        })),
    )
    .await;
    Ok(updated)
}
