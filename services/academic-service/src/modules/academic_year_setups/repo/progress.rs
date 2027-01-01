use super::{Semester, first, source_semester};
use crate::modules::academic_year_setups::domain::{
    AcademicYearSetupDto, SetupPart, SetupProgressDto, Years,
};
use service_kit::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

const CLASSES: &str = "SELECT c.academic_year_id AS period,c.grade_id,c.code FROM classrooms c
    WHERE c.deleted_at IS NULL AND c.academic_year_id IN ($1,$2)";
const CURRICULA: &str = "SELECT academic_year_id AS period,lower(name) AS name FROM curricula
    WHERE deleted_at IS NULL AND academic_year_id IN ($1,$2)";
const SUBJECTS:&str="SELECT c.academic_year_id AS period,lower(c.name) AS name,cs.subject_id
    FROM curricula c JOIN curriculum_subjects cs ON cs.curriculum_id=c.id JOIN subjects s ON s.id=cs.subject_id
    WHERE c.deleted_at IS NULL AND cs.deleted_at IS NULL AND s.deleted_at IS NULL AND c.academic_year_id IN ($1,$2)";
const HOMEROOMS: &str = "SELECT h.semester_id AS period,c.grade_id,c.code
    FROM classroom_supervisors h JOIN classrooms c ON c.id=h.classroom_id
    JOIN semesters sem ON sem.id=h.semester_id AND sem.academic_year_id=c.academic_year_id
    WHERE h.deleted_at IS NULL AND c.deleted_at IS NULL AND h.semester_id IN ($1,$2)";
const ASSIGNMENTS: &str = "SELECT DISTINCT a.semester_id AS period,c.grade_id,c.code,a.subject_id
    FROM teaching_assignments a JOIN classrooms c ON c.id=a.classroom_id
    JOIN semesters sem ON sem.id=a.semester_id AND sem.academic_year_id=c.academic_year_id
    WHERE a.deleted_at IS NULL AND c.deleted_at IS NULL AND a.semester_id IN ($1,$2)";
const LESSONS: &str =
    "SELECT a.semester_id AS period,c.grade_id,c.code,a.subject_id,j.day,j.time_slot_id
    FROM teaching_assignments a JOIN classrooms c ON c.id=a.classroom_id
    JOIN semesters sem ON sem.id=a.semester_id AND sem.academic_year_id=c.academic_year_id
    JOIN schedules j ON j.teaching_assignment_id=a.id JOIN time_slots t ON t.id=j.time_slot_id
    WHERE a.deleted_at IS NULL AND c.deleted_at IS NULL AND a.semester_id IN ($1,$2)
    AND j.deleted_at IS NULL AND t.deleted_at IS NULL";

async fn progress(
    conn: &mut PgConnection,
    rows: &'static str,
    keys: &'static str,
    source: Option<Uuid>,
    target: Option<Uuid>,
) -> Result<SetupProgressDto, AppError> {
    let sql=format!("WITH items AS ({rows}), missing AS (
        SELECT {keys} FROM items WHERE period=$1 EXCEPT ALL SELECT {keys} FROM items WHERE period=$2)
        SELECT count(*) FILTER (WHERE period=$1),count(*) FILTER (WHERE period=$2),
            (SELECT count(*) FROM missing) FROM items");
    let (source, target, missing) = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(source)
        .bind(target)
        .fetch_one(conn)
        .await?;
    Ok(SetupProgressDto {
        source,
        target,
        missing,
    })
}

fn semester_counts(rows: &[Semester], years: Years) -> SetupProgressDto {
    let mut counts = SetupProgressDto {
        source: 0,
        target: 0,
        missing: 0,
    };
    for row in rows {
        if row.academic_year_id == years.target {
            counts.target += 1;
        } else {
            counts.source += 1;
            if !rows
                .iter()
                .any(|other| other.academic_year_id == years.target && other.type_id == row.type_id)
            {
                counts.missing += 1;
            }
        }
    }
    counts
}

pub(in crate::modules::academic_year_setups) async fn status(
    conn: &mut PgConnection,
    years: Years,
    rows: &[Semester],
) -> Result<AcademicYearSetupDto, AppError> {
    let source = Some(years.source);
    let target = Some(years.target);
    let destination = first(rows, years.target);
    let from = |part| source_semester(rows, years.source, part);
    let grades_without_curriculum = sqlx::query_scalar(
        "SELECT count(*) FROM grades g WHERE g.deleted_at IS NULL AND g.is_active AND NOT EXISTS (
        SELECT 1 FROM grade_academic_years a JOIN curricula c ON c.id=a.curriculum_id
        WHERE a.academic_year_id=$1 AND a.grade_id=g.id AND c.deleted_at IS NULL)",
    )
    .bind(years.target)
    .fetch_one(&mut *conn)
    .await?;
    Ok(AcademicYearSetupDto {
        semesters: semester_counts(rows, years),
        classrooms: progress(conn, CLASSES, "grade_id,code", source, target).await?,
        curricula: progress(conn, CURRICULA, "name", source, target).await?,
        curriculum_subjects: progress(conn, SUBJECTS, "name,subject_id", source, target).await?,
        grades_without_curriculum,
        enrollments: None,
        homeroom_teachers: progress(
            conn,
            HOMEROOMS,
            "grade_id,code",
            from(SetupPart::HomeroomTeachers),
            destination,
        )
        .await?,
        teaching_assignments: progress(
            conn,
            ASSIGNMENTS,
            "grade_id,code,subject_id",
            from(SetupPart::TeachingAssignments),
            destination,
        )
        .await?,
        schedules: progress(
            conn,
            LESSONS,
            "grade_id,code,subject_id,day,time_slot_id",
            from(SetupPart::Schedules),
            destination,
        )
        .await?,
    })
}
