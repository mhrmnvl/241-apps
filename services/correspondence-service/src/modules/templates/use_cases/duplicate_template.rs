use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::categories;
use crate::modules::templates::domain::{
    LetterTemplate, ValidatedCreateTemplate, build_duplicate_name,
};
use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

fn build_copy_input(existing: LetterTemplate) -> ValidatedCreateTemplate {
    ValidatedCreateTemplate {
        category_id: existing.category_id,
        name: build_duplicate_name(&existing.name),
        layout_type: existing.layout_type,
        entity_source: existing.entity_source,
        default_subject: existing.default_subject,
        default_attachment_label: existing.default_attachment_label,
        show_recipient_block: existing.show_recipient_block,
        default_recipient_html: existing.default_recipient_html,
        show_basmalah: existing.show_basmalah,
        show_hijri_date: existing.show_hijri_date,
        show_closing_motto: existing.show_closing_motto,
        body_html: existing.body_html,
        decree_sections: existing.decree_sections,
        has_appendix: existing.has_appendix,
        appendix_title: existing.appendix_title,
        appendix_html: existing.appendix_html,
        is_active: existing.is_active,
    }
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    actor_user_id: &str,
    actor_id: Uuid,
    id: Uuid,
) -> Result<LetterTemplate, AppError> {
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Template surat tidak ditemukan"))?;
    let source_id = existing.id;
    categories::find_category_by_id(&state.pool, existing.category_id)
        .await?
        .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))?;
    let copy_input = build_copy_input(existing);
    let created = repo::create(&state.pool, actor_id, &copy_input).await?;
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: "correspondence-templates.duplicate".to_owned(),
            resource: "letter_template".to_owned(),
            resource_id: Some(created.id.to_string()),
            metadata: Some(json!({
                "sourceId": source_id,
                "name": created.name,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    Ok(created)
}
