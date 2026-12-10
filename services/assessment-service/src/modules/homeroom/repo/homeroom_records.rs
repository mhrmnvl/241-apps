use std::collections::HashMap;

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::homeroom::dtos::{HomeroomExtracurricularDto, HomeroomStudentInput};
use crate::shared::types::{PredicateLetter, PromotionStatus};

#[derive(Debug, Clone)]
pub(crate) struct StoredHomeroomRecord {
    pub extracurriculars: Vec<HomeroomExtracurricularDto>,
    pub worship_conduct: Option<PredicateLetter>,
    pub moral_conduct: Option<PredicateLetter>,
    pub diligence: Option<PredicateLetter>,
    pub discipline: Option<PredicateLetter>,
    pub neatness: Option<PredicateLetter>,
    pub cleanliness: Option<PredicateLetter>,
    pub sick_days: Option<i32>,
    pub excused_days: Option<i32>,
    pub absent_days: Option<i32>,
    pub homeroom_note: Option<String>,
    pub cocurricular_note: Option<String>,
    pub promotion_status: Option<PromotionStatus>,
    pub promotion_target: Option<String>,
}

#[derive(sqlx::FromRow)]
struct HomeroomDbRow {
    enrollment_id: Uuid,
    extracurriculars: Value,
    worship_conduct: Option<String>,
    moral_conduct: Option<String>,
    diligence: Option<String>,
    discipline: Option<String>,
    neatness: Option<String>,
    cleanliness: Option<String>,
    sick_days: Option<i32>,
    excused_days: Option<i32>,
    absent_days: Option<i32>,
    homeroom_note: Option<String>,
    cocurricular_note: Option<String>,
    promotion_status: Option<String>,
    promotion_target: Option<String>,
}

fn parse_extracurriculars(raw: &Value) -> Vec<HomeroomExtracurricularDto> {
    let Some(items) = raw.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(Value::as_object)
        .map(|obj| HomeroomExtracurricularDto {
            name: obj
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            score: obj.get("score").and_then(Value::as_f64),
            grade: obj
                .get("grade")
                .and_then(Value::as_str)
                .and_then(|s| PredicateLetter::from_db(s).ok()),
            description: obj
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
        .collect()
}

fn parse_predicate(raw: Option<&str>) -> Option<PredicateLetter> {
    raw.and_then(|v| PredicateLetter::from_db(v).ok())
}

pub(crate) async fn find_by_enrollments(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, StoredHomeroomRecord>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, HomeroomDbRow>(
        "SELECT enrollment_id, extracurriculars, worship_conduct, moral_conduct, \
         diligence, discipline, neatness, cleanliness, sick_days, excused_days, \
         absent_days, homeroom_note, cocurricular_note, promotion_status, promotion_target \
         FROM homeroom_records \
         WHERE enrollment_id = ANY($1)",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        map.insert(
            row.enrollment_id,
            StoredHomeroomRecord {
                extracurriculars: parse_extracurriculars(&row.extracurriculars),
                worship_conduct: parse_predicate(row.worship_conduct.as_deref()),
                moral_conduct: parse_predicate(row.moral_conduct.as_deref()),
                diligence: parse_predicate(row.diligence.as_deref()),
                discipline: parse_predicate(row.discipline.as_deref()),
                neatness: parse_predicate(row.neatness.as_deref()),
                cleanliness: parse_predicate(row.cleanliness.as_deref()),
                sick_days: row.sick_days,
                excused_days: row.excused_days,
                absent_days: row.absent_days,
                homeroom_note: row.homeroom_note,
                cocurricular_note: row.cocurricular_note,
                promotion_status: row
                    .promotion_status
                    .as_deref()
                    .and_then(|s| PromotionStatus::from_db(s).ok()),
                promotion_target: row.promotion_target,
            },
        );
    }
    Ok(map)
}

const UPSERT_HOMEROOM_SQL: &str = "INSERT INTO homeroom_records \
    (enrollment_id, extracurriculars, worship_conduct, moral_conduct, diligence, \
     discipline, neatness, cleanliness, sick_days, excused_days, absent_days, \
     homeroom_note, cocurricular_note, promotion_status, promotion_target, updated_at) \
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, NOW()) \
    ON CONFLICT (enrollment_id) DO UPDATE SET \
     extracurriculars = EXCLUDED.extracurriculars, \
     worship_conduct = EXCLUDED.worship_conduct, \
     moral_conduct = EXCLUDED.moral_conduct, \
     diligence = EXCLUDED.diligence, \
     discipline = EXCLUDED.discipline, \
     neatness = EXCLUDED.neatness, \
     cleanliness = EXCLUDED.cleanliness, \
     sick_days = EXCLUDED.sick_days, \
     excused_days = EXCLUDED.excused_days, \
     absent_days = EXCLUDED.absent_days, \
     homeroom_note = EXCLUDED.homeroom_note, \
     cocurricular_note = EXCLUDED.cocurricular_note, \
     promotion_status = EXCLUDED.promotion_status, \
     promotion_target = EXCLUDED.promotion_target, \
     updated_at = NOW()";

pub(crate) async fn upsert_many_tx(
    pool: &PgPool,
    students: &[HomeroomStudentInput],
) -> Result<(), AppError> {
    if students.is_empty() {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    for student in students {
        let extras = serde_json::to_value(&student.extracurriculars)
            .map_err(|err| AppError::internal(format!("serialize extracurriculars: {err}")))?;
        sqlx::query(UPSERT_HOMEROOM_SQL)
            .bind(student.enrollment_id)
            .bind(extras)
            .bind(student.worship_conduct.map(PredicateLetter::as_str))
            .bind(student.moral_conduct.map(PredicateLetter::as_str))
            .bind(student.diligence.map(PredicateLetter::as_str))
            .bind(student.discipline.map(PredicateLetter::as_str))
            .bind(student.neatness.map(PredicateLetter::as_str))
            .bind(student.cleanliness.map(PredicateLetter::as_str))
            .bind(student.sick_days)
            .bind(student.excused_days)
            .bind(student.absent_days)
            .bind(&student.homeroom_note)
            .bind(&student.cocurricular_note)
            .bind(student.promotion_status.map(PromotionStatus::as_str))
            .bind(&student.promotion_target)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}
