use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::activities::{ActivityCategory, ActivityStatus};
use crate::modules::dashboard::dto::{DashboardActivityItemDto, LetterTypeCountDto};
use crate::modules::letters::LetterType;

pub(in crate::modules::dashboard) struct SummaryCounts {
    pub open_incidents: i64,
    pub monthly_tardiness: i64,
    pub active_cases: i64,
    pub students_currently_out: i64,
}

#[derive(FromRow)]
struct LetterTypeCountRow {
    letter_type: String,
    count: i64,
}

#[derive(FromRow)]
struct RecentActivityRow {
    id: Uuid,
    title: String,
    category: String,
    semester_id: Option<Uuid>,
    academic_year_label: Option<String>,
    start_date: jiff_sqlx::Date,
    end_date: jiff_sqlx::Date,
    location: Option<String>,
    pic_name_snapshot: Option<String>,
    participant_count: Option<i32>,
    status: String,
}

pub(in crate::modules::dashboard) async fn load_summary_counts(
    pool: &PgPool,
    semester_id: Option<Uuid>,
    month_start: Date,
    next_month_start: Date,
    today: Date,
) -> Result<SummaryCounts, AppError> {
    let open_incidents: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM student_incidents
         WHERE deleted_at IS NULL
           AND kind = 'VIOLATION'
           AND status IN ('OPEN', 'FOLLOW_UP')
           AND ($1::uuid IS NULL OR semester_id = $1)",
    )
    .bind(semester_id)
    .fetch_one(pool)
    .await?;

    let monthly_tardiness: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM student_incidents
         WHERE deleted_at IS NULL
           AND kind = 'TARDINESS'
           AND occurred_on >= $1
           AND occurred_on < $2",
    )
    .bind(jiff_sqlx::Date::from(month_start))
    .bind(jiff_sqlx::Date::from(next_month_start))
    .fetch_one(pool)
    .await?;

    let active_cases: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM counseling_cases
         WHERE deleted_at IS NULL
           AND status IN ('OPEN', 'IN_PROGRESS', 'MONITORING')",
    )
    .fetch_one(pool)
    .await?;

    let students_currently_out: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM student_gate_passes
         WHERE deleted_at IS NULL
           AND status = 'OUT'
           AND pass_date = $1",
    )
    .bind(jiff_sqlx::Date::from(today))
    .fetch_one(pool)
    .await?;

    Ok(SummaryCounts {
        open_incidents,
        monthly_tardiness,
        active_cases,
        students_currently_out,
    })
}

pub(in crate::modules::dashboard) async fn load_issued_letters_by_type(
    pool: &PgPool,
    semester_id: Option<Uuid>,
) -> Result<Vec<LetterTypeCountDto>, AppError> {
    let rows: Vec<LetterTypeCountRow> = sqlx::query_as(
        "SELECT letter_type, COUNT(*) AS count
         FROM counseling_letters
         WHERE deleted_at IS NULL
           AND status IN ('ISSUED', 'SIGNED_ARCHIVED')
           AND ($1::uuid IS NULL OR semester_id = $1)
         GROUP BY letter_type
         ORDER BY letter_type ASC",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(LetterTypeCountDto {
                letter_type: LetterType::from_db(&row.letter_type)?,
                count: row.count,
            })
        })
        .collect()
}

pub(in crate::modules::dashboard) async fn load_recent_activities(
    pool: &PgPool,
) -> Result<Vec<DashboardActivityItemDto>, AppError> {
    let rows: Vec<RecentActivityRow> = sqlx::query_as(
        "SELECT id, title, category, semester_id, academic_year_label,
                start_date, end_date, location, pic_name_snapshot,
                participant_count, status
         FROM student_activities
         WHERE deleted_at IS NULL
         ORDER BY start_date DESC, id ASC
         LIMIT 5",
    )
    .fetch_all(pool)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(DashboardActivityItemDto {
                id: row.id,
                title: row.title,
                category: ActivityCategory::from_db(&row.category)?,
                semester_id: row.semester_id,
                academic_year_label: row.academic_year_label,
                start_date: row.start_date.to_jiff(),
                end_date: row.end_date.to_jiff(),
                location: row.location,
                pic_name_snapshot: row.pic_name_snapshot,
                participant_count: row.participant_count,
                status: ActivityStatus::from_db(&row.status)?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use platform_core::time::jakarta_tz;

    use super::*;
    use crate::modules::dashboard::domain::jakarta_month_bounds;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn monthly_tardiness_and_out_passes_follow_jakarta_utc_midnight(
        pool: PgPool,
    ) -> TestResult {
        let student_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let mar_31 = jiff::civil::date(2026, 3, 31);
        let apr_01 = jiff::civil::date(2026, 4, 1);

        for occurred_on in [mar_31, apr_01] {
            sqlx::query(
                "INSERT INTO student_incidents
                    (kind, student_id, student_user_id, student_name_snapshot, occurred_on,
                     occurred_time, severity, points, summary, status, reported_by_user_id, recorded_by_user_id)
                 VALUES ('TARDINESS', $1, $2, 'Ahmad', $3, '07:15', 'LIGHT', 2, 'Terlambat', 'OPEN', $2, $2)",
            )
            .bind(student_id)
            .bind(user_id)
            .bind(jiff_sqlx::Date::from(occurred_on))
            .execute(&pool)
            .await?;
        }
        for (idx, pass_date) in [mar_31, apr_01].iter().enumerate() {
            sqlx::query(
                "INSERT INTO student_gate_passes
                    (pass_number, student_id, student_user_id, student_name_snapshot, pass_date,
                     direction, reason_category, reason, departure_time, status, approved_by_user_id)
                 VALUES ($1, $2, $3, 'Ahmad', $4, 'EXIT_RETURN', 'FAMILY', 'Izin', '09:00', 'OUT', $3)",
            )
            .bind(format!("IZ-2026-010{idx}"))
            .bind(student_id)
            .bind(user_id)
            .bind(jiff_sqlx::Date::from(*(pass_date)))
            .execute(&pool)
            .await?;
        }

        let utc_late_mar_31: Timestamp = "2026-03-31T17:30:00Z".parse()?;
        let (start, end, today) = jakarta_month_bounds(utc_late_mar_31, &jakarta_tz());
        let counts = load_summary_counts(&pool, None, start, end, today).await?;
        assert_eq!(counts.monthly_tardiness, 1);
        assert_eq!(counts.students_currently_out, 1);
        Ok(())
    }
}
