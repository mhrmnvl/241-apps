pub(super) mod reader;
pub(super) mod writer;

use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{AnnouncementRow, AnnouncementWaveInfo};

pub(super) const BASE_SELECT: &str = "SELECT a.id, a.wave_id, a.title, a.content, a.is_published, a.published_at, a.created_by_id, a.created_at, a.updated_at, w.name AS wave_name, w.code AS wave_code FROM admission_announcements a LEFT JOIN admission_waves w ON w.id = a.wave_id";

#[derive(Debug, FromRow)]
pub(super) struct AnnouncementDbRow {
    id: Uuid,
    wave_id: Option<Uuid>,
    title: String,
    content: String,
    is_published: bool,
    published_at: Option<jiff_sqlx::Timestamp>,
    created_by_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    wave_name: Option<String>,
    wave_code: Option<String>,
}

impl From<AnnouncementDbRow> for AnnouncementRow {
    fn from(row: AnnouncementDbRow) -> Self {
        let wave = match (row.wave_id, row.wave_name, row.wave_code) {
            (Some(id), Some(name), Some(code)) => Some(AnnouncementWaveInfo { id, name, code }),
            _ => None,
        };
        Self {
            id: row.id,
            wave_id: row.wave_id,
            wave,
            title: row.title,
            content: row.content,
            is_published: row.is_published,
            published_at: row.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_by_id: row.created_by_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}
