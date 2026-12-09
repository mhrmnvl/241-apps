use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileSummaryResponseDto;

#[derive(FromRow)]
struct SummaryRow {
    user_id: Uuid,
    identifier: String,
    is_active: bool,
    name: String,
    gender: String,
    nik: String,
    avatar_storage_key: Option<String>,
    birth_place: String,
    birth_date: NaiveDate,
    email: Option<String>,
    phone: Option<String>,
    religion_name: Option<String>,
}

impl From<SummaryRow> for ProfileSummaryResponseDto {
    fn from(r: SummaryRow) -> Self {
        Self {
            user_id: r.user_id.to_string(),
            identifier: r.identifier,
            is_active: r.is_active,
            name: r.name,
            gender: r.gender,
            nik: r.nik,
            avatar_storage_key: r.avatar_storage_key,
            birth_place: r.birth_place,
            birth_date: r.birth_date,
            email: r.email,
            phone: r.phone,
            religion_name: r.religion_name,
        }
    }
}

pub async fn find_summaries_by_user_ids(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileSummaryResponseDto>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SummaryRow> = sqlx::query_as(
        "SELECT p.user_id, u.identifier, u.is_active, p.name, p.gender, p.nik,
                f.storage_key AS avatar_storage_key, p.birth_place, p.birth_date,
                p.email, p.phone, r.name AS religion_name
         FROM profiles p
         JOIN users u ON u.id = p.user_id
         LEFT JOIN files f ON f.id = p.avatar_file_id AND f.deleted_at IS NULL
         LEFT JOIN religions r ON r.id = p.religion_id AND r.deleted_at IS NULL
         WHERE p.user_id = ANY($1)
         ORDER BY p.user_id ASC",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
