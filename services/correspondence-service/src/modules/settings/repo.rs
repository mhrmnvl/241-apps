use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::settings::domain::{
    BootstrapSettingValues, CorrespondenceSetting, DEFAULT_SETTING_KEY, SettingAssetSlot,
    UpdateSettingInput,
};
use crate::platform::identity_lookup::SchoolProfileRef;

const SETTING_COLS: &str = "id, key, institution_code, default_city, arabic_institution_name, \
    institution_title, accreditation_bar, logo_storage_key, \
    stamp_storage_key, basmalah_storage_key, closing_motto_arabic, default_number_pattern, \
    updated_by_id, created_at, updated_at";

const SETTING_ALIAS_COLS: &str = "cs.id, cs.key, cs.institution_code, cs.default_city, \
    cs.arabic_institution_name, cs.institution_title, cs.accreditation_bar, cs.logo_storage_key, cs.stamp_storage_key, cs.basmalah_storage_key, \
    cs.closing_motto_arabic, cs.default_number_pattern, cs.updated_by_id, cs.created_at, \
    cs.updated_at";

#[derive(FromRow)]
pub(super) struct SettingRow {
    id: Uuid,
    key: String,
    institution_code: String,
    default_city: String,
    arabic_institution_name: String,
    institution_title: String,
    accreditation_bar: Option<String>,
    logo_storage_key: Option<String>,
    stamp_storage_key: Option<String>,
    basmalah_storage_key: Option<String>,
    closing_motto_arabic: String,
    default_number_pattern: String,
    updated_by_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl SettingRow {
    pub(super) fn storage_key(&self, slot: SettingAssetSlot) -> Option<&str> {
        match slot {
            SettingAssetSlot::Logo => self.logo_storage_key.as_deref(),
            SettingAssetSlot::Stamp => self.stamp_storage_key.as_deref(),
            SettingAssetSlot::Basmalah => self.basmalah_storage_key.as_deref(),
        }
    }

    pub(super) fn with_school(self, school: SchoolProfileRef) -> CorrespondenceSetting {
        let r = self;
        CorrespondenceSetting {
            id: r.id,
            key: r.key,
            institution_code: r.institution_code,
            default_city: r.default_city,
            arabic_institution_name: r.arabic_institution_name,
            institution_title: r.institution_title,
            address_lines: school.address.unwrap_or_default(),
            phone: school.phone,
            email: school.email,
            accreditation_bar: r.accreditation_bar,
            logo_storage_key: r.logo_storage_key,
            stamp_storage_key: r.stamp_storage_key,
            basmalah_storage_key: r.basmalah_storage_key,
            closing_motto_arabic: r.closing_motto_arabic,
            default_number_pattern: r.default_number_pattern,
            updated_by_id: r.updated_by_id,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        }
    }
}

#[derive(FromRow)]
struct SettingAssetUpdateRow {
    #[sqlx(flatten)]
    setting: SettingRow,
    previous_key: Option<String>,
}

fn patch_pair(patch: &PatchField<String>) -> (bool, Option<&str>) {
    (patch.is_changed(), patch.value().map(String::as_str))
}

pub(super) async fn find_default(pool: &PgPool) -> Result<Option<SettingRow>, AppError> {
    let sql = format!("SELECT {SETTING_COLS} FROM correspondence_settings WHERE key = $1");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(DEFAULT_SETTING_KEY)
        .fetch_optional(pool)
        .await?)
}

pub(super) async fn insert_default_if_missing(
    pool: &PgPool,
    values: &BootstrapSettingValues,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO correspondence_settings (
            key, institution_code, default_city, arabic_institution_name,
            institution_title, address_lines, accreditation_bar,
            closing_motto_arabic, default_number_pattern
         ) VALUES ($1, $2, $3, $4, $5, '', $6, $7, $8)
         ON CONFLICT (key) DO NOTHING",
    )
    .bind(DEFAULT_SETTING_KEY)
    .bind(&values.institution_code)
    .bind(&values.default_city)
    .bind(&values.arabic_institution_name)
    .bind(&values.institution_title)
    .bind(&values.accreditation_bar)
    .bind(&values.closing_motto_arabic)
    .bind(&values.default_number_pattern)
    .execute(pool)
    .await?;
    Ok(())
}

pub(super) async fn update_default(
    pool: &PgPool,
    input: &UpdateSettingInput,
    actor_id: Uuid,
) -> Result<SettingRow, AppError> {
    let (acc_set, acc_val) = patch_pair(&input.accreditation_bar);
    let sql = format!(
        "UPDATE correspondence_settings
         SET institution_code = COALESCE($2, institution_code),
             default_city = COALESCE($3, default_city),
             arabic_institution_name = COALESCE($4, arabic_institution_name),
             institution_title = COALESCE($5, institution_title),
             accreditation_bar = CASE WHEN $6 THEN $7 ELSE accreditation_bar END,
             closing_motto_arabic = COALESCE($8, closing_motto_arabic),
             default_number_pattern = COALESCE($9, default_number_pattern),
             updated_by_id = $10, updated_at = now()
         WHERE key = $1 RETURNING {SETTING_COLS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(DEFAULT_SETTING_KEY)
        .bind(&input.institution_code)
        .bind(&input.default_city)
        .bind(&input.arabic_institution_name)
        .bind(&input.institution_title)
        .bind(acc_set)
        .bind(acc_val)
        .bind(&input.closing_motto_arabic)
        .bind(&input.default_number_pattern)
        .bind(actor_id)
        .fetch_one(pool)
        .await?)
}

pub(super) async fn set_asset_key(
    pool: &PgPool,
    slot: SettingAssetSlot,
    new_key: &str,
    actor_id: Uuid,
) -> Result<(SettingRow, Option<String>), AppError> {
    let column = match slot {
        SettingAssetSlot::Logo => "logo_storage_key",
        SettingAssetSlot::Stamp => "stamp_storage_key",
        SettingAssetSlot::Basmalah => "basmalah_storage_key",
    };
    let sql = format!(
        "UPDATE correspondence_settings AS cs
         SET {column} = $2, updated_by_id = $3, updated_at = now()
         FROM (SELECT id, {column} AS previous_key FROM correspondence_settings
               WHERE key = $1 FOR UPDATE) AS prev
         WHERE cs.id = prev.id RETURNING {SETTING_ALIAS_COLS}, prev.previous_key"
    );
    let row: SettingAssetUpdateRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(DEFAULT_SETTING_KEY)
        .bind(new_key)
        .bind(actor_id)
        .fetch_one(pool)
        .await?;
    Ok((row.setting, row.previous_key))
}

pub(super) async fn is_asset_referenced_by_snapshot(
    pool: &PgPool,
    snapshot_key: &str,
    storage_key: &str,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM outgoing_letters
         WHERE deleted_at IS NULL AND letterhead_snapshot->>$1 = $2)",
    )
    .bind(snapshot_key)
    .bind(storage_key)
    .fetch_one(pool)
    .await?)
}
