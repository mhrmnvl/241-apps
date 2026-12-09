use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::activities::domain::{ActivityStatus, CreateActivityInput};
use crate::modules::activities::repo::{self, NewActivity};
use crate::modules::activities::use_cases::{
    ActivityDetailDto, map_activity_detail, write_activity_audit,
};
use crate::state::CounselingState;

fn truncate_chars(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

pub(super) async fn resolve_pic_name(
    state: &CounselingState,
    pic_user_id: Option<Uuid>,
) -> Result<Option<String>, AppError> {
    let Some(uid) = pic_user_id else {
        return Ok(None);
    };
    let names = state.profile_lookup.resolve_names(&[uid]).await?;
    Ok(names
        .get(&uid)
        .map(String::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| truncate_chars(name, 150)))
}

pub(crate) async fn execute(
    state: &CounselingState,
    actor_user_id: &str,
    actor_uuid: Uuid,
    input: CreateActivityInput,
) -> Result<ActivityDetailDto, AppError> {
    let validated = input.validate()?;
    let pic_name = resolve_pic_name(state, validated.pic_user_id).await?;
    let status = validated.status.unwrap_or(ActivityStatus::Planned);
    let row = NewActivity {
        title: &validated.title,
        category: validated.category,
        semester_id: validated.semester_id,
        academic_year_label: validated.academic_year_label.as_deref(),
        start_date: validated.start_date,
        end_date: validated.end_date,
        location: validated.location.as_deref(),
        pic_user_id: validated.pic_user_id,
        pic_name_snapshot: pic_name.as_deref(),
        participant_count: validated.participant_count,
        status,
        summary: validated.summary.as_deref(),
        created_by_user_id: actor_uuid,
    };
    let created = repo::commands::insert_activity(&state.pool, &row).await?;
    write_activity_audit(
        state.audit_log.as_ref(),
        actor_user_id,
        "counseling.activity.created",
        "student_activity",
        created.id,
        Some(json!({
            "title": created.title,
            "category": created.category,
            "status": created.status,
        })),
    )
    .await;
    Ok(map_activity_detail(created, Vec::new(), Vec::new()))
}
