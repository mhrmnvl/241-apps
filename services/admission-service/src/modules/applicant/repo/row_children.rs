use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::applicant::domain::dto_parts::{
    ApplicationAchievementDto, ApplicationScholarshipDto,
};
use crate::modules::files::FileSummaryDto;

pub(super) fn file_summary(
    id: Option<Uuid>,
    filename: Option<String>,
    original_name: Option<String>,
    mime_type: Option<String>,
    size_bytes: Option<i32>,
    storage_key: Option<String>,
) -> Option<FileSummaryDto> {
    Some(FileSummaryDto {
        id: id?,
        filename: filename?,
        original_name: original_name?,
        mime_type: mime_type?,
        size_bytes: size_bytes?,
        storage_key: storage_key?,
    })
}

#[derive(Debug, FromRow)]
pub struct AchievementDbRow {
    pub id: Uuid,
    pub sort_order: i32,
    pub year: i32,
    pub competition_name: String,
    pub competition_field_id: Option<Uuid>,
    pub organizer: Option<String>,
    pub competition_level_id: Option<Uuid>,
    pub rank: Option<String>,
    pub file_id: Option<Uuid>,
    pub f_id: Option<Uuid>,
    pub f_filename: Option<String>,
    pub f_original_name: Option<String>,
    pub f_mime_type: Option<String>,
    pub f_size_bytes: Option<i32>,
    pub f_storage_key: Option<String>,
}

impl From<AchievementDbRow> for ApplicationAchievementDto {
    fn from(r: AchievementDbRow) -> Self {
        let file = file_summary(
            r.f_id,
            r.f_filename,
            r.f_original_name,
            r.f_mime_type,
            r.f_size_bytes,
            r.f_storage_key,
        );
        Self {
            id: r.id,
            sort_order: r.sort_order,
            year: r.year,
            competition_name: r.competition_name,
            competition_field_id: r.competition_field_id,
            organizer: r.organizer,
            competition_level_id: r.competition_level_id,
            rank: r.rank,
            file_id: r.file_id,
            file,
        }
    }
}

#[derive(Debug, FromRow)]
pub struct ScholarshipDbRow {
    pub id: Uuid,
    pub sort_order: i32,
    pub year: i32,
    pub category_id: Option<Uuid>,
    pub scholarship_name: String,
    pub provider_name: Option<String>,
    pub provider_type_id: Option<Uuid>,
    pub duration: Option<String>,
    pub kip_number: Option<String>,
    pub amount: Option<i64>,
    pub file_id: Option<Uuid>,
    pub f_id: Option<Uuid>,
    pub f_filename: Option<String>,
    pub f_original_name: Option<String>,
    pub f_mime_type: Option<String>,
    pub f_size_bytes: Option<i32>,
    pub f_storage_key: Option<String>,
}

impl From<ScholarshipDbRow> for ApplicationScholarshipDto {
    fn from(r: ScholarshipDbRow) -> Self {
        let file = file_summary(
            r.f_id,
            r.f_filename,
            r.f_original_name,
            r.f_mime_type,
            r.f_size_bytes,
            r.f_storage_key,
        );
        Self {
            id: r.id,
            sort_order: r.sort_order,
            year: r.year,
            category_id: r.category_id,
            scholarship_name: r.scholarship_name,
            provider_name: r.provider_name,
            provider_type_id: r.provider_type_id,
            duration: r.duration,
            kip_number: r.kip_number,
            amount: r.amount,
            file_id: r.file_id,
            file,
        }
    }
}
