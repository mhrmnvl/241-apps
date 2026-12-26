use service_kit::error::AppError;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::shared::report_card_builder::REPORT_CARD_FORMAT_SETTINGS_KEY;
use crate::shared::report_card_types::ReportCardFormatSettingsDto;

pub(super) async fn save_settings(
    pool: &PgPool,
    settings: &ReportCardFormatSettingsDto,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO report_card_format_settings (key, print_place, print_date, conduct_scale, updated_at) \
         VALUES ($1, $2, $3, $4, now()) \
         ON CONFLICT (key) DO UPDATE SET \
          print_place = EXCLUDED.print_place, \
          print_date = EXCLUDED.print_date, \
          conduct_scale = EXCLUDED.conduct_scale, \
          updated_at = now()",
    )
    .bind(REPORT_CARD_FORMAT_SETTINGS_KEY)
    .bind(&settings.print_place)
    .bind(&settings.print_date)
    .bind(Json(&settings.conduct_scale))
    .execute(pool)
    .await?;
    Ok(())
}
