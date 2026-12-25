use platform_core::error::AppError;
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::conduct_words::fill_missing_words;
use crate::shared::rapor_builder::read_stored_rapor;
use crate::shared::rapor_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, PrintedExtracurricularDto,
    PrintedPersonalityDto,
};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct ReportCardSnapshotSections {
    pub personality: Vec<PrintedPersonalityDto>,
    pub extracurriculars: Vec<PrintedExtracurricularDto>,
    pub cocurriculars: Vec<PrintedCocurricularDto>,
    pub cocurricular_note: Option<String>,
    pub achievements: Vec<PrintedAchievementDto>,
    pub absence: Option<PrintedAbsenceDto>,
    pub homeroom_note: Option<String>,
    pub class_size: Option<usize>,
    pub promotion: Option<String>,
}

#[derive(sqlx::FromRow)]
struct SnapshotDbRow {
    rapor_snapshot: Option<Value>,
}

pub(crate) async fn find_snapshot_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ReportCardSnapshotSections>, AppError> {
    let row = sqlx::query_as::<_, SnapshotDbRow>(
        "SELECT rapor_snapshot FROM report_cards WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(stored) = row.and_then(|found| found.rapor_snapshot) else {
        return Ok(None);
    };
    let mut sections: ReportCardSnapshotSections = read_stored_rapor(id, stored)?;
    fill_missing_words(&mut sections.personality, &mut sections.extracurriculars);
    Ok(Some(sections))
}
