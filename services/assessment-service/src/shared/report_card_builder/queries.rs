use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::shared::report_card_assemble::ReportCardHomeroomRecord;
use crate::shared::report_card_types::{
    ReportCardFormatSettingsDto, default_report_card_format_settings,
};
use crate::shared::types::{PredicateLetter, PredicateWord, PromotionStatus};

pub(crate) const REPORT_CARD_FORMAT_SETTINGS_KEY: &str = "school";

#[derive(sqlx::FromRow)]
struct SettingsRow {
    print_place: Option<String>,
    print_date: Option<String>,
    conduct_scale: Json<Vec<PredicateWord>>,
}

#[derive(sqlx::FromRow)]
struct HomeroomRow {
    enrollment_id: Uuid,
    worship_conduct: Option<String>,
    moral_conduct: Option<String>,
    diligence: Option<String>,
    sick_days: Option<i32>,
    excused_days: Option<i32>,
    absent_days: Option<i32>,
    homeroom_note: Option<String>,
    cocurricular_note: Option<String>,
    promotion_status: Option<String>,
    promotion_target: Option<String>,
}

#[derive(sqlx::FromRow)]
struct ExtraScoreRow {
    extracurricular_id: Uuid,
    enrollment_id: Uuid,
    grade: Option<String>,
    description: Option<String>,
}

pub(crate) async fn load_report_card_format_settings(
    pool: &PgPool,
) -> Result<ReportCardFormatSettingsDto, AppError> {
    let row = sqlx::query_as::<_, SettingsRow>(
        "SELECT print_place, print_date, conduct_scale \
         FROM report_card_format_settings \
         WHERE key = $1",
    )
    .bind(REPORT_CARD_FORMAT_SETTINGS_KEY)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        Some(found) => ReportCardFormatSettingsDto {
            print_place: found.print_place,
            print_date: found.print_date,
            conduct_scale: found.conduct_scale.0,
        },
        None => default_report_card_format_settings(),
    })
}

fn parse_letter(raw: Option<&str>) -> Option<PredicateLetter> {
    raw.and_then(|v| PredicateLetter::from_db(v).ok())
}

pub(crate) async fn load_homeroom_records(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, ReportCardHomeroomRecord>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, HomeroomRow>(
        "SELECT enrollment_id, worship_conduct, moral_conduct, diligence, \
         sick_days, excused_days, absent_days, homeroom_note, cocurricular_note, \
         promotion_status, promotion_target \
         FROM homeroom_records \
         WHERE enrollment_id = ANY($1)",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(
            row.enrollment_id,
            ReportCardHomeroomRecord {
                extracurriculars: Vec::new(),
                worship_conduct: parse_letter(row.worship_conduct.as_deref()),
                moral_conduct: parse_letter(row.moral_conduct.as_deref()),
                diligence: parse_letter(row.diligence.as_deref()),
                sick_days: row.sick_days,
                excused_days: row.excused_days,
                absent_days: row.absent_days,
                homeroom_note: row.homeroom_note,
                cocurricular_note: row.cocurricular_note,
                promotion_status: row
                    .promotion_status
                    .as_deref()
                    .and_then(|v| PromotionStatus::from_db(v).ok()),
                promotion_target: row.promotion_target,
            },
        );
    }
    Ok(out)
}

pub(crate) async fn load_extracurricular_scores(
    pool: &PgPool,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<(Uuid, Uuid), (Option<PredicateLetter>, Option<String>)>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, ExtraScoreRow>(
        "SELECT extracurricular_id, enrollment_id, grade, description \
         FROM extracurricular_scores \
         WHERE semester_id = $1 AND enrollment_id = ANY($2)",
    )
    .bind(semester_id)
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(
            (row.extracurricular_id, row.enrollment_id),
            (parse_letter(row.grade.as_deref()), row.description),
        );
    }
    Ok(out)
}
