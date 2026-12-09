use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::algo::{dedup_preserve_order, plan_teaching};
use super::schedule_sync::{load_periods, sync_schedules};
use super::teaching_plan::sync_teaching_plan;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimetableSeedReport {
    pub semester_id: Uuid,
    pub classrooms_count: usize,
    pub subjects_count: usize,
    pub assignments_created: usize,
    pub assignments_reassigned: usize,
    pub assignments_retired: usize,
    pub assignments_total: usize,
    pub schedules_created: usize,
    pub capacity: usize,
}

#[derive(sqlx::FromRow)]
struct ActiveSemesterRow {
    id: Uuid,
    academic_year_id: Uuid,
}

#[derive(sqlx::FromRow)]
pub(super) struct ClassroomRow {
    pub id: Uuid,
    pub code: String,
}

async fn load_classrooms_and_subjects(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(Vec<ClassroomRow>, Vec<Uuid>), Box<dyn std::error::Error>> {
    let classrooms: Vec<ClassroomRow> = sqlx::query_as(
        "SELECT id, code
         FROM classrooms
         WHERE deleted_at IS NULL AND academic_year_id = $1
         ORDER BY code ASC, id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(&mut **tx)
    .await?;
    if classrooms.is_empty() {
        return Err("no classrooms found in active academic year".into());
    }

    let subject_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM subjects
         WHERE deleted_at IS NULL
         ORDER BY code ASC NULLS LAST, id ASC",
    )
    .fetch_all(&mut **tx)
    .await?;
    if subject_ids.is_empty() {
        return Err("no active subjects found".into());
    }
    Ok((classrooms, subject_ids))
}

pub async fn run(
    pool: &PgPool,
    employee_ids: &[Uuid],
) -> Result<TimetableSeedReport, Box<dyn std::error::Error>> {
    let employees = dedup_preserve_order(employee_ids);
    if employees.is_empty() {
        return Err("employee_ids must not be empty".into());
    }

    let semester: ActiveSemesterRow = sqlx::query_as(
        "SELECT id, academic_year_id
         FROM semesters
         WHERE is_active = true AND deleted_at IS NULL
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?
    .ok_or("no active semester found")?;

    let mut tx = pool.begin().await?;
    let (classrooms, subject_ids) =
        load_classrooms_and_subjects(&mut tx, semester.academic_year_id).await?;
    let classroom_ids: Vec<Uuid> = classrooms.iter().map(|c| c.id).collect();
    let plan = plan_teaching(&classroom_ids, &subject_ids, &employees);
    let plan_counts = sync_teaching_plan(&mut tx, semester.id, &classroom_ids, &plan).await?;
    let periods = load_periods(&mut tx).await?;
    let outcome = sync_schedules(&mut tx, semester.id, &classrooms, &periods).await?;
    tx.commit().await?;

    Ok(TimetableSeedReport {
        semester_id: semester.id,
        classrooms_count: classrooms.len(),
        subjects_count: subject_ids.len(),
        assignments_created: plan_counts.created,
        assignments_reassigned: plan_counts.reassigned,
        assignments_retired: plan_counts.retired,
        assignments_total: outcome.assignments_total,
        schedules_created: outcome.schedules_created,
        capacity: outcome.capacity,
    })
}
