use std::collections::BTreeMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use super::domain::PersisReportSetting;

#[derive(sqlx::FromRow)]
struct SettingRow {
    subject_mapping: Json<BTreeMap<String, Option<String>>>,
    band_descriptions: Json<BTreeMap<String, Vec<String>>>,
    above_target_min: i32,
    on_target_min: i32,
}

pub(super) struct StoredPackage {
    pub package_code: String,
    pub archive: Vec<u8>,
    pub uploaded_at: Timestamp,
}

pub(super) async fn find_setting(pool: &PgPool) -> Result<Option<PersisReportSetting>, AppError> {
    let row = sqlx::query_as::<_, SettingRow>(
        "SELECT subject_mapping, band_descriptions, above_target_min, on_target_min \
         FROM persis_report_settings",
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|row| PersisReportSetting {
        subject_mapping: row.subject_mapping.0,
        band_descriptions: row.band_descriptions.0,
        above_target_min: row.above_target_min,
        on_target_min: row.on_target_min,
    }))
}

pub(super) async fn save_setting(
    pool: &PgPool,
    setting: &PersisReportSetting,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO persis_report_settings \
             (id, subject_mapping, band_descriptions, above_target_min, on_target_min) \
         VALUES (1, $1, $2, $3, $4) \
         ON CONFLICT (id) DO UPDATE SET \
             subject_mapping = EXCLUDED.subject_mapping, \
             band_descriptions = EXCLUDED.band_descriptions, \
             above_target_min = EXCLUDED.above_target_min, \
             on_target_min = EXCLUDED.on_target_min, \
             updated_at = NOW()",
    )
    .bind(Json(&setting.subject_mapping))
    .bind(Json(&setting.band_descriptions))
    .bind(setting.above_target_min)
    .bind(setting.on_target_min)
    .execute(pool)
    .await?;
    Ok(())
}

pub(super) async fn find_package(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<StoredPackage>, AppError> {
    let row = sqlx::query_as::<_, (String, Vec<u8>, jiff_sqlx::Timestamp)>(
        "SELECT package_code, archive, uploaded_at FROM persis_report_packages \
         WHERE classroom_id = $1 AND semester_id = $2",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(
        row.map(|(package_code, archive, uploaded_at)| StoredPackage {
            package_code,
            archive,
            uploaded_at: uploaded_at.to_jiff(),
        }),
    )
}

pub(super) async fn save_package(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    package_code: &str,
    archive: &[u8],
    user_id: Uuid,
) -> Result<Timestamp, AppError> {
    let uploaded_at: jiff_sqlx::Timestamp = sqlx::query_scalar(
        "INSERT INTO persis_report_packages \
             (classroom_id, semester_id, package_code, archive, uploaded_by_user_id) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (classroom_id, semester_id) DO UPDATE SET \
             package_code = EXCLUDED.package_code, \
             archive = EXCLUDED.archive, \
             uploaded_by_user_id = EXCLUDED.uploaded_by_user_id, \
             uploaded_at = NOW() \
         RETURNING uploaded_at",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(package_code)
    .bind(archive)
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(uploaded_at.to_jiff())
}
