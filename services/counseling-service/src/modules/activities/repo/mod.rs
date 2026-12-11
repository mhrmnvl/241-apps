pub(super) mod activities;
pub(super) mod commands;
pub(super) mod documents;

use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use platform_core::patch::PatchField;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::activities::domain::{ActivityCategory, ActivitySortBy, ActivityStatus};
use crate::modules::letters::{LetterStatus, LetterType};

#[derive(Debug, Clone, Default)]
pub(in crate::modules::activities) struct ListActivitiesFilter {
    pub category: Option<ActivityCategory>,
    pub semester_id: Option<Uuid>,
    pub status: Option<ActivityStatus>,
    pub search: Option<String>,
    pub sort_by: ActivitySortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::activities) struct ActivityRecordRow {
    pub id: Uuid,
    pub title: String,
    pub category: String,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
    pub location: Option<String>,
    pub pic_user_id: Option<Uuid>,
    pub pic_name_snapshot: Option<String>,
    pub participant_count: Option<i32>,
    pub status: String,
    pub summary: Option<String>,
    pub document_count: i64,
    pub linked_letter_count: i64,
    pub created_by_user_id: Uuid,
    pub updated_by_user_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::activities) struct ActivityRecord {
    pub id: Uuid,
    pub title: String,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: Date,
    pub end_date: Date,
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<ActivityRecordRow> for ActivityRecord {
    type Error = AppError;

    fn try_from(row: ActivityRecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            title: row.title,
            category: ActivityCategory::from_db(&row.category)?,
            semester_id: row.semester_id,
            academic_year_label: row.academic_year_label,
            start_date: row.start_date.to_jiff(),
            end_date: row.end_date.to_jiff(),
            location: row.location,
            pic_user_id: row.pic_user_id,
            pic_name_snapshot: row.pic_name_snapshot,
            participant_count: row.participant_count,
            status: ActivityStatus::from_db(&row.status)?,
            summary: row.summary,
            document_count: row.document_count,
            linked_letter_count: row.linked_letter_count,
            created_by_user_id: row.created_by_user_id,
            updated_by_user_id: row.updated_by_user_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::activities) struct LinkedLetterRow {
    pub id: Uuid,
    pub letter_type: String,
    pub letter_number: Option<String>,
    pub status: String,
    pub subject: String,
    pub letter_date: jiff_sqlx::Date,
}

#[derive(Debug, Clone)]
pub(in crate::modules::activities) struct LinkedLetterRecord {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub letter_number: Option<String>,
    pub status: LetterStatus,
    pub subject: String,
    pub letter_date: Date,
}

impl TryFrom<LinkedLetterRow> for LinkedLetterRecord {
    type Error = AppError;

    fn try_from(row: LinkedLetterRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            letter_type: LetterType::from_db(&row.letter_type)?,
            letter_number: row.letter_number,
            status: LetterStatus::from_db(&row.status)?,
            subject: row.subject,
            letter_date: row.letter_date.to_jiff(),
        })
    }
}

pub(in crate::modules::activities) struct NewActivity<'a> {
    pub title: &'a str,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<&'a str>,
    pub start_date: Date,
    pub end_date: Date,
    pub location: Option<&'a str>,
    pub pic_user_id: Option<Uuid>,
    pub pic_name_snapshot: Option<&'a str>,
    pub participant_count: Option<i32>,
    pub status: ActivityStatus,
    pub summary: Option<&'a str>,
    pub created_by_user_id: Uuid,
}

pub(in crate::modules::activities) struct ActivityPicPatch {
    pub pic_user_id: PatchField<Uuid>,
    pub pic_name_snapshot: PatchField<String>,
}
