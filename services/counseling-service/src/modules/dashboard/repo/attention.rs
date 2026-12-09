use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::dashboard::dto::AttentionStudentDto;

#[derive(FromRow)]
struct AttentionStudentRow {
    student_id: Uuid,
    student_nis: Option<String>,
    student_name: String,
    classroom_name: Option<String>,
    violation_count: i64,
    tardiness_count: i64,
    total_points: i64,
    active_warning_level: Option<i16>,
}

const ATTENTION_SQL: &str = "
    WITH incident_agg AS (
        SELECT si.student_id,
               COUNT(*) FILTER (WHERE si.kind = 'VIOLATION')::BIGINT AS violation_count,
               COUNT(*) FILTER (WHERE si.kind = 'TARDINESS')::BIGINT AS tardiness_count,
               COALESCE(SUM(si.points), 0)::BIGINT AS total_points
        FROM student_incidents si
        WHERE si.deleted_at IS NULL
          AND ($1::uuid IS NULL OR si.semester_id = $1)
        GROUP BY si.student_id
    ),
    warning_agg AS (
        SELECT cl.student_id,
               MAX(cl.warning_level)::SMALLINT AS active_warning_level
        FROM counseling_letters cl
        WHERE cl.deleted_at IS NULL
          AND cl.letter_type = 'WARNING_LETTER'
          AND cl.status IN ('ISSUED', 'SIGNED_ARCHIVED')
          AND cl.student_id IS NOT NULL
          AND (($2::text IS NOT NULL AND TRIM(COALESCE(cl.academic_year_label, '')) = $2)
               OR cl.semester_id = ANY($3))
        GROUP BY cl.student_id
    ),
    attention AS (
        SELECT COALESCE(ia.student_id, wa.student_id) AS student_id,
               COALESCE(ia.violation_count, 0)::BIGINT AS violation_count,
               COALESCE(ia.tardiness_count, 0)::BIGINT AS tardiness_count,
               COALESCE(ia.total_points, 0)::BIGINT AS total_points,
               wa.active_warning_level
        FROM incident_agg ia
        FULL OUTER JOIN warning_agg wa ON wa.student_id = ia.student_id
        WHERE COALESCE(ia.violation_count, 0) >= 2
           OR COALESCE(ia.tardiness_count, 0) >= 3
           OR wa.active_warning_level IS NOT NULL
    ),
    snapshots AS (
        SELECT DISTINCT ON (student_id)
               student_id, student_nis_snapshot, student_name_snapshot, classroom_name_snapshot
        FROM (
            SELECT student_id, student_nis_snapshot, student_name_snapshot, classroom_name_snapshot,
                   occurred_on AS sort_date, created_at
            FROM student_incidents
            WHERE deleted_at IS NULL AND student_id IN (SELECT student_id FROM attention)
            UNION ALL
            SELECT student_id, student_nis_snapshot, student_name_snapshot, classroom_name_snapshot,
                   letter_date AS sort_date, created_at
            FROM counseling_letters
            WHERE deleted_at IS NULL AND student_id IN (SELECT student_id FROM attention)
              AND student_name_snapshot IS NOT NULL
        ) src
        ORDER BY student_id, sort_date DESC, created_at DESC
    )
    SELECT a.student_id,
           sn.student_nis_snapshot AS student_nis,
           COALESCE(sn.student_name_snapshot, 'Santri') AS student_name,
           sn.classroom_name_snapshot AS classroom_name,
           a.violation_count,
           a.tardiness_count,
           a.total_points,
           a.active_warning_level
    FROM attention a
    LEFT JOIN snapshots sn ON sn.student_id = a.student_id
    ORDER BY a.active_warning_level DESC NULLS LAST,
             a.violation_count DESC,
             a.tardiness_count DESC,
             a.student_id ASC
    LIMIT 15
";

pub(in crate::modules::dashboard) async fn load_attention_students(
    pool: &PgPool,
    semester_id: Option<Uuid>,
    active_ay_label: Option<&str>,
    active_year_semester_ids: &[Uuid],
) -> Result<Vec<AttentionStudentDto>, AppError> {
    let rows: Vec<AttentionStudentRow> = sqlx::query_as(ATTENTION_SQL)
        .bind(semester_id)
        .bind(active_ay_label)
        .bind(active_year_semester_ids)
        .fetch_all(pool)
        .await?;

    Ok(rows
        .into_iter()
        .map(|row| AttentionStudentDto {
            student_id: row.student_id,
            student_nis: row.student_nis,
            student_name: row.student_name,
            classroom_name: row.classroom_name,
            violation_count: row.violation_count,
            tardiness_count: row.tardiness_count,
            total_points: row.total_points,
            active_warning_level: row.active_warning_level,
        })
        .collect())
}
