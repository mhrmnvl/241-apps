use platform_core::error::AppError;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::shared::rapor_builder::RAPOR_FORMAT_SETTINGS_KEY;
use crate::shared::rapor_types::RaporFormatSettingsDto;

pub(super) async fn save_settings(
    pool: &PgPool,
    settings: &RaporFormatSettingsDto,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO rapor_format_settings (key, print_place, print_date, conduct_scale, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (key) DO UPDATE SET \
          print_place = EXCLUDED.print_place, \
          print_date = EXCLUDED.print_date, \
          conduct_scale = EXCLUDED.conduct_scale, \
          updated_at = now()",
    )
    .bind(RAPOR_FORMAT_SETTINGS_KEY)
    .bind(&settings.print_place)
    .bind(&settings.print_date)
    .bind(Json(&settings.conduct_scale))
    .execute(pool)
    .await?;
    Ok(())
}
