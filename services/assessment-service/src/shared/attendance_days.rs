use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::shared::report_card_types::PrintedAbsenceDto;

macro_rules! attendance_days {
    () => {
        "(SELECT DISTINCT ON (enrollment_id, date) enrollment_id, date, status \
          FROM attendances \
          WHERE deleted_at IS NULL \
          ORDER BY enrollment_id, date, \
           array_position(ARRAY['PRESENT', 'LATE', 'SICK', 'EXCUSED', 'ABSENT'], status::text) \
         ) AS attendance_days "
    };
}

pub(crate) use attendance_days;

#[derive(sqlx::FromRow)]
struct AbsenceRow {
    enrollment_id: Uuid,
    sick_days: i32,
    excused_days: i32,
    absent_days: i32,
}

pub async fn absence_days(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, PrintedAbsenceDto>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, AbsenceRow>(concat!(
        "SELECT enrollment_id, \
         (COUNT(*) FILTER (WHERE status = 'SICK'))::int AS sick_days, \
         (COUNT(*) FILTER (WHERE status = 'EXCUSED'))::int AS excused_days, \
         (COUNT(*) FILTER (WHERE status = 'ABSENT'))::int AS absent_days \
         FROM ",
        attendance_days!(),
        "WHERE enrollment_id = ANY($1) GROUP BY enrollment_id"
    ))
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.enrollment_id,
                PrintedAbsenceDto {
                    sick_days: row.sick_days,
                    excused_days: row.excused_days,
                    absent_days: row.absent_days,
                },
            )
        })
        .collect())
}
