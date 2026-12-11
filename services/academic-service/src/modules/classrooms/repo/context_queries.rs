use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
pub(crate) struct ContextStructureRow {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub president_id: Option<Uuid>,
    pub vice_president_id: Option<Uuid>,
    pub secretary_id: Option<Uuid>,
    pub treasurer_id: Option<Uuid>,
    pub c_grade_id: Uuid,
    pub c_academic_year_id: Uuid,
    pub c_code: String,
    pub c_name: Option<String>,
    pub c_capacity: i32,
    pub c_is_active: bool,
    pub s_academic_year_id: Uuid,
    pub s_type_id: Uuid,
    pub s_start_date: Option<jiff_sqlx::Date>,
    pub s_end_date: Option<jiff_sqlx::Date>,
    pub s_is_active: bool,
    pub ay_id: Uuid,
    pub ay_name: String,
    pub ay_is_active: bool,
}

#[derive(FromRow)]
pub(crate) struct ContextSupervisorRow {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
    pub c_grade_id: Uuid,
    pub c_academic_year_id: Uuid,
    pub c_code: String,
    pub c_name: Option<String>,
    pub c_capacity: i32,
    pub c_is_active: bool,
    pub s_academic_year_id: Uuid,
    pub s_type_id: Uuid,
    pub s_start_date: Option<jiff_sqlx::Date>,
    pub s_end_date: Option<jiff_sqlx::Date>,
    pub s_is_active: bool,
    pub ay_id: Uuid,
    pub ay_name: String,
    pub ay_is_active: bool,
}

#[derive(FromRow)]
pub(crate) struct ContextSubjectRow {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    pub subj_code: Option<String>,
    pub subj_name: String,
    pub c_code: String,
    pub c_name: Option<String>,
    pub c_grade_id: Uuid,
    pub c_academic_year_id: Uuid,
    pub c_capacity: i32,
    pub g_level: i32,
    pub g_name: String,
    pub g_is_active: bool,
    pub s_academic_year_id: Uuid,
    pub s_type_id: Uuid,
    pub s_start_date: Option<jiff_sqlx::Date>,
    pub s_end_date: Option<jiff_sqlx::Date>,
    pub s_is_active: bool,
    pub ay_id: Uuid,
    pub ay_name: String,
    pub ay_is_active: bool,
}

pub(crate) async fn find_context_structure(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Option<ContextStructureRow>, AppError> {
    let row: Option<ContextStructureRow> = sqlx::query_as(
        "SELECT
            cs.id, cs.classroom_id, cs.semester_id,
            cs.president_id, cs.vice_president_id, cs.secretary_id, cs.treasurer_id,
            c.grade_id AS c_grade_id, c.academic_year_id AS c_academic_year_id,
            c.code AS c_code, c.name AS c_name, c.capacity AS c_capacity, c.is_active AS c_is_active,
            s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
            s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
            ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
         FROM classroom_structures cs
         JOIN classrooms c ON c.id = cs.classroom_id
         JOIN semesters s ON s.id = cs.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE cs.classroom_id = $1
           AND cs.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($2::uuid IS NULL OR cs.semester_id = $2)
         ORDER BY ay.name DESC, cs.id ASC
         LIMIT 1",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_context_supervisor(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Option<ContextSupervisorRow>, AppError> {
    let row: Option<ContextSupervisorRow> = sqlx::query_as(
        "SELECT
            sv.id, sv.classroom_id, sv.employee_id, sv.semester_id,
            c.grade_id AS c_grade_id, c.academic_year_id AS c_academic_year_id,
            c.code AS c_code, c.name AS c_name, c.capacity AS c_capacity, c.is_active AS c_is_active,
            s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
            s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
            ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
         FROM classroom_supervisors sv
         JOIN classrooms c ON c.id = sv.classroom_id
         JOIN semesters s ON s.id = sv.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE sv.classroom_id = $1
           AND sv.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($2::uuid IS NULL OR sv.semester_id = $2)
         ORDER BY ay.name DESC, sv.id ASC
         LIMIT 1",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn list_context_subjects(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ContextSubjectRow>, AppError> {
    let rows: Vec<ContextSubjectRow> = sqlx::query_as(
        "SELECT
            ta.id, ta.employee_id, ta.subject_id, ta.classroom_id, ta.semester_id, ta.passing_score,
            subj.code AS subj_code, subj.name AS subj_name,
            c.code AS c_code, c.name AS c_name, c.grade_id AS c_grade_id,
            c.academic_year_id AS c_academic_year_id, c.capacity AS c_capacity,
            g.level AS g_level, g.name AS g_name, g.is_active AS g_is_active,
            s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
            s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
            ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
         FROM teaching_assignments ta
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         JOIN semesters s ON s.id = ta.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE ta.classroom_id = $1
           AND ta.deleted_at IS NULL
           AND subj.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($2::uuid IS NULL OR ta.semester_id = $2)
         ORDER BY subj.name ASC, ta.id ASC
         LIMIT $3",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
