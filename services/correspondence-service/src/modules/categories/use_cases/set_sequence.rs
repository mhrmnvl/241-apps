use platform_core::audit_log::audit;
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
    let default_year = i32::from(today_jakarta(&state.tz).year());
    let (year, last_number) = input.validate(default_year)?;
    let (category_code, updated) =
        repo::set_sequence(&state.pool, category_id, year, last_number).await?;
    audit(
        state.audit_log.as_ref(),
        Some(actor_user_id.to_owned()),
        "correspondence-categories.set-sequence",
        Some(category_id.to_string()),
        Some(json!({
            "categoryCode": category_code,
            "year": updated.year,
            "lastNumber": updated.last_number,
        })),
    )
    .await;
    Ok(updated)
}
