pub(super) mod create;
pub(super) mod delete;
pub(super) mod documents;
pub(super) mod get;
pub(super) mod list;
pub(super) mod update;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::activities::domain::{ActivityCategory, ActivityDocType, ActivityStatus};
use crate::modules::activities::repo::documents::ActivityDocumentRecord;
use crate::modules::activities::repo::{ActivityRecord, LinkedLetterRecord};
use crate::modules::attachments::AttachmentSummaryDto;
use crate::modules::letters::{LetterStatus, LetterType};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityDto {
    pub id: Uuid,
    pub title: String,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub location: Option<String>,
    pub pic_user_id: Option<Uuid>,
    pub pic_name_snapshot: Option<String>,
    pub participant_count: Option<i32>,
    pub status: ActivityStatus,
    pub summary: Option<String>,
    pub document_count: i64,
    pub linked_letter_count: i64,
    pub created_by_user_id: Uuid,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityDocumentDto {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub doc_type: ActivityDocType,
    pub title: String,
    pub notes: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub attachment: AttachmentSummaryDto,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityLinkedLetterDto {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub letter_number: Option<String>,
    pub status: LetterStatus,
    pub subject: String,
    pub letter_date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityDetailDto {
    pub id: Uuid,
    pub title: String,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub location: Option<String>,
    pub pic_user_id: Option<Uuid>,
    pub pic_name_snapshot: Option<String>,
    pub participant_count: Option<i32>,
    pub status: ActivityStatus,
    pub summary: Option<String>,
    pub document_count: i64,
    pub linked_letter_count: i64,
    pub created_by_user_id: Uuid,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub documents: Vec<ActivityDocumentDto>,
    pub linked_letters: Vec<ActivityLinkedLetterDto>,
}

impl From<ActivityRecord> for ActivityDto {
    fn from(r: ActivityRecord) -> Self {
        Self {
            id: r.id,
            title: r.title,
            category: r.category,
            semester_id: r.semester_id,
            academic_year_label: r.academic_year_label,
            start_date: r.start_date,
            end_date: r.end_date,
            location: r.location,
            pic_user_id: r.pic_user_id,
            pic_name_snapshot: r.pic_name_snapshot,
            participant_count: r.participant_count,
            status: r.status,
            summary: r.summary,
            document_count: r.document_count,
            linked_letter_count: r.linked_letter_count,
            created_by_user_id: r.created_by_user_id,
            updated_by_user_id: r.updated_by_user_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

impl From<ActivityDocumentRecord> for ActivityDocumentDto {
    fn from(r: ActivityDocumentRecord) -> Self {
        Self {
            id: r.id,
            activity_id: r.activity_id,
            doc_type: r.doc_type,
            title: r.title,
            notes: r.notes,
            sort_order: r.sort_order,
            created_at: r.created_at,
            attachment: AttachmentSummaryDto::from(r.attachment),
        }
    }
}

impl From<LinkedLetterRecord> for ActivityLinkedLetterDto {
    fn from(r: LinkedLetterRecord) -> Self {
        Self {
            id: r.id,
            letter_type: r.letter_type,
            letter_number: r.letter_number,
            status: r.status,
            subject: r.subject,
            letter_date: r.letter_date,
        }
    }
}

pub(super) fn map_activity_detail(
    r: ActivityRecord,
    documents: Vec<ActivityDocumentRecord>,
    linked_letters: Vec<LinkedLetterRecord>,
) -> ActivityDetailDto {
    ActivityDetailDto {
        id: r.id,
        title: r.title,
        category: r.category,
        semester_id: r.semester_id,
        academic_year_label: r.academic_year_label,
        start_date: r.start_date,
        end_date: r.end_date,
        location: r.location,
        pic_user_id: r.pic_user_id,
        pic_name_snapshot: r.pic_name_snapshot,
        participant_count: r.participant_count,
        status: r.status,
        summary: r.summary,
        document_count: r.document_count,
        linked_letter_count: r.linked_letter_count,
        created_by_user_id: r.created_by_user_id,
        updated_by_user_id: r.updated_by_user_id,
        created_at: r.created_at,
        updated_at: r.updated_at,
        documents: documents
            .into_iter()
            .map(ActivityDocumentDto::from)
            .collect(),
        linked_letters: linked_letters
            .into_iter()
            .map(ActivityLinkedLetterDto::from)
            .collect(),
    }
}

pub(super) async fn write_activity_audit(
    audit_log: &dyn AuditLogClient,
    actor_user_id: &str,
    action: &str,
    resource: &str,
    resource_id: Uuid,
    metadata: Option<Value>,
) {
    safe_write_audit(
        audit_log,
        AuditLogEntry {
            user_id: Some(actor_user_id.to_owned()),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
