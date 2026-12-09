use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::json;
use uuid::Uuid;

use crate::modules::activities::domain::UpdateActivityInput;
use crate::modules::activities::repo::{self, ActivityPicPatch};
use crate::modules::activities::use_cases::create::resolve_pic_name;
use crate::modules::activities::use_cases::{
    ActivityDetailDto, map_activity_detail, write_activity_audit,
};
use crate::state::CounselingState;

async fn resolve_pic_patch(
    state: &CounselingState,
    pic_user_id: PatchField<Uuid>,
) -> Result<ActivityPicPatch, AppError> {
    let pic_name_snapshot = match pic_user_id {
        PatchField::Unchanged => PatchField::Unchanged,
        PatchField::Clear => PatchField::Clear,
        PatchField::Set(uid) => match resolve_pic_name(state, Some(uid)).await? {
            Some(name) => PatchField::Set(name),
            None => PatchField::Clear,
        },
    };
    Ok(ActivityPicPatch {
        pic_user_id,
        pic_name_snapshot,
    })
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    id: Uuid,
    input: UpdateActivityInput,
) -> Result<ActivityDetailDto, AppError> {
    let validated = input.validate()?;
    let pic_patch = resolve_pic_patch(state, validated.pic_user_id.clone()).await?;
    let updated =
        repo::commands::update_activity(&state.pool, id, actor_uuid, &validated, &pic_patch)
            .await?;
    write_activity_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.activity.updated",
        "student_activity",
        updated.id,
        Some(json!({
            "title": updated.title,
            "status": updated.status,
        })),
    )
    .await;
    let documents = repo::documents::list_for_activity(&state.pool, id).await?;
    let linked_letters = repo::activities::list_linked_letters(&state.pool, id).await?;
    Ok(map_activity_detail(updated, documents, linked_letters))
}
