pub(super) mod reader;
pub(super) mod writer;

use jiff::civil::Date;
use sqlx::FromRow;
use uuid::Uuid;

pub(crate) use reader::{
    count_filled_by_wave, find_active_wave, find_open_wave, is_wave_full_by_id, is_wave_unexpired,
};

use super::domain::WaveRow;

pub(super) const WAVE_COLS: &str = "id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, description, is_active, last_registration_seq, created_at, updated_at";

#[derive(Debug, FromRow)]
pub(super) struct WaveDbRow {
    id: Uuid,
    name: String,
    code: String,
    academic_year_id: Uuid,
    start_date: jiff_sqlx::Date,
    end_date: jiff_sqlx::Date,
    quota: i32,
    registration_fee: i64,
    description: Option<String>,
    is_active: bool,
    last_registration_seq: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<WaveDbRow> for WaveRow {
    fn from(row: WaveDbRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            code: row.code,
            academic_year_id: row.academic_year_id,
            start_date: row.start_date.to_jiff(),
            end_date: row.end_date.to_jiff(),
            quota: row.quota,
            registration_fee: row.registration_fee,
            description: row.description,
            is_active: row.is_active,
            last_registration_seq: row.last_registration_seq,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

#[derive(Debug, FromRow)]
pub(super) struct WaveWithCountDbRow {
    #[sqlx(flatten)]
    pub wave: WaveDbRow,
    pub applications_count: i64,
}

#[derive(Debug, Clone)]
pub(super) struct WaveRepoInput {
    pub name: String,
    pub code: String,
    pub academic_year_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub quota: i32,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
}
