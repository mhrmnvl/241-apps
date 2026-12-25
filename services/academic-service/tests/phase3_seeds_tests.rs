mod common;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::process::Command;

use academic_service::seeds::timetable::{
    ClassAssignmentInput, ClassTimetableInput, TEACHING_DAYS, TimetablePeriod, TimetableRow,
    blocked_lesson_periods, build_timetable, parse_employee_ids, plan_teaching,
};
use academic_service::seeds::{check_not_production, reference_data, timetable};
use academic_service::shared::day::Day;
use common::TestResult;
use jiff::civil::{Date, Time, date};
use jiff_sqlx::ToSqlx;
use sqlx::PgPool;
use uuid::Uuid;

fn assert_prod_cli_blocked(flag: &str, env_key: &str, env_val: &str) -> TestResult {
    let output = Command::new(env!("CARGO_BIN_EXE_academic-service"))
        .arg(flag)
        .env_remove("APP_ENV")
        .env_remove("NODE_ENV")
        .env_remove("RUST_ENV")
        .env_remove("SEED_EMPLOYEE_IDS")
        .env(env_key, env_val)
        .env(
            "DATABASE_URL",
            "postgres://invalid:invalid@127.0.0.1:1/never_connect",
        )
        .output()?;
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr).to_lowercase();
    assert!(
        stderr.contains("production"),
        "expected production refusal for {flag} with {env_key}={env_val}, got: {stderr}"
    );
    Ok(())
}

#[test]
fn seed_production_guard_blocks_app_node_and_rust_env() -> TestResult {
    assert!(check_not_production(None, None, None).is_ok());
    assert!(check_not_production(Some(""), Some("development"), Some("staging")).is_ok());
    assert!(check_not_production(Some("test"), Some("local"), None).is_ok());

    for val in ["production", "PRODUCTION", " production ", "\tProduction\n"] {
        assert!(check_not_production(Some(val), None, None).is_err());
        assert!(check_not_production(None, Some(val), None).is_err());
        assert!(check_not_production(None, None, Some(val)).is_err());
    }

    for flag in ["--seed-reference-data", "--seed-timetable"] {
        assert_prod_cli_blocked(flag, "APP_ENV", "production")?;
        assert_prod_cli_blocked(flag, "NODE_ENV", "PRODUCTION")?;
        assert_prod_cli_blocked(flag, "RUST_ENV", " production ")?;
    }
    Ok(())
}

async fn insert_year(
    pool: &PgPool,
    name: &str,
    start_year: i32,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(start_year)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn insert_semester_type(
    pool: &PgPool,
    name: &str,
    sequence: i32,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2) RETURNING id",
    )
    .bind(name)
    .bind(sequence)
    .fetch_one(pool)
    .await
}

async fn insert_semester(
    pool: &PgPool,
    year_id: Uuid,
    type_id: Uuid,
    is_active: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(is_active)
    .fetch_one(pool)
    .await
}

async fn assert_calendar_row(
    pool: &PgPool,
    title: &str,
    expected_semester: Option<Uuid>,
    expected_start: Date,
    expected_end: Date,
) -> TestResult {
    let row: (Option<Uuid>, jiff_sqlx::Date, jiff_sqlx::Date) = sqlx::query_as(
        "SELECT semester_id, start_date, end_date
         FROM academic_calendars
         WHERE title = $1 AND deleted_at IS NULL",
    )
    .bind(title)
    .fetch_one(pool)
    .await?;
    assert_eq!(row.0, expected_semester);
    assert_eq!(row.1.to_jiff(), expected_start);
    assert_eq!(row.2.to_jiff(), expected_end);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seed_reference_data_creates_10_types_14_calendars_and_is_idempotent(
    pool: PgPool,
) -> TestResult {
    let missing_year = reference_data::run(&pool).await;
    assert!(missing_year.is_err());

    let types_before: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM academic_calendar_types WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let cals_before: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM academic_calendars WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    assert_eq!(types_before, 0);
    assert_eq!(cals_before, 0);

    let year_id = insert_year(&pool, "2025/2026", 2025, true).await?;
    let odd_type = insert_semester_type(&pool, "ODD", 1).await?;
    let even_type = insert_semester_type(&pool, "EVEN", 2).await?;
    let odd_sem = insert_semester(&pool, year_id, odd_type, true).await?;
    let even_sem = insert_semester(&pool, year_id, even_type, false).await?;

    let first = reference_data::run(&pool).await?;
    assert_eq!(first.academic_year_id, year_id);
    assert_eq!(first.calendar_types_created, 10);
    assert_eq!(first.calendar_types_total, 10);
    assert_eq!(first.calendars_created, 14);
    assert_eq!(first.calendars_total, 14);

    assert_calendar_row(
        &pool,
        "Awal Semester Ganjil",
        Some(odd_sem),
        date(2025, 7, 15),
        date(2025, 7, 15),
    )
    .await?;
    assert_calendar_row(
        &pool,
        "Awal Semester Genap",
        Some(even_sem),
        date(2026, 1, 6),
        date(2026, 1, 6),
    )
    .await?;
    assert_calendar_row(
        &pool,
        "Hari Kemerdekaan Republik Indonesia",
        None,
        date(2025, 8, 17),
        date(2025, 8, 17),
    )
    .await?;
    assert_calendar_row(
        &pool,
        "Asesmen Sumatif Tengah Semester Ganjil",
        Some(odd_sem),
        date(2025, 10, 7),
        date(2025, 10, 11),
    )
    .await?;
    assert_calendar_row(
        &pool,
        "Asesmen Sumatif Akhir Semester Genap",
        Some(even_sem),
        date(2026, 5, 26),
        date(2026, 5, 30),
    )
    .await?;

    let second = reference_data::run(&pool).await?;
    assert_eq!(second.calendar_types_created, 0);
    assert_eq!(second.calendar_types_total, 10);
    assert_eq!(second.calendars_created, 0);
    assert_eq!(second.calendars_total, 14);

    let types_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM academic_calendar_types WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    let cals_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM academic_calendars WHERE deleted_at IS NULL")
            .fetch_one(&pool)
            .await?;
    assert_eq!(types_count, 10);
    assert_eq!(cals_count, 14);
    Ok(())
}

fn assert_blocked_periods_pure() {
    let l1 = Uuid::from_u128(1);
    let l2 = Uuid::from_u128(2);
    let ceremony = Uuid::from_u128(3);
    let friday_break = Uuid::from_u128(4);
    let periods = vec![
        TimetablePeriod {
            id: l1,
            start_minutes: 420,
            end_minutes: 460,
            is_lesson: true,
            days: Vec::new(),
        },
        TimetablePeriod {
            id: l2,
            start_minutes: 460,
            end_minutes: 500,
            is_lesson: true,
            days: Vec::new(),
        },
        TimetablePeriod {
            id: ceremony,
            start_minutes: 420,
            end_minutes: 460,
            is_lesson: false,
            days: vec![Day::Monday],
        },
        TimetablePeriod {
            id: friday_break,
            start_minutes: 450,
            end_minutes: 470,
            is_lesson: false,
            days: vec![Day::Friday],
        },
    ];
    let blocked = blocked_lesson_periods(&periods, &TEACHING_DAYS);
    assert_eq!(blocked.get(&Day::Monday), Some(&HashSet::from([l1])));
    assert_eq!(blocked.get(&Day::Friday), Some(&HashSet::from([l1, l2])));
    for day in [Day::Tuesday, Day::Wednesday, Day::Thursday, Day::Saturday] {
        assert_eq!(blocked.get(&day), Some(&HashSet::new()));
    }
}

fn assert_plan_and_timetable_pure() -> TestResult {
    let classes = [
        Uuid::from_u128(10),
        Uuid::from_u128(11),
        Uuid::from_u128(12),
    ];
    let subjects = [Uuid::from_u128(20), Uuid::from_u128(21)];
    let employees = [
        Uuid::from_u128(30),
        Uuid::from_u128(31),
        Uuid::from_u128(32),
    ];
    assert!(plan_teaching(&[], &subjects, &employees).is_empty());
    assert!(plan_teaching(&classes, &[], &employees).is_empty());
    assert!(plan_teaching(&classes, &subjects, &[]).is_empty());

    let plan = plan_teaching(&classes, &subjects, &employees);
    assert_eq!(plan.len(), 6);
    assert_eq!(plan.get(&(classes[0], subjects[0])), Some(&employees[0]));
    assert_eq!(plan.get(&(classes[1], subjects[0])), Some(&employees[2]));
    assert_eq!(plan.get(&(classes[2], subjects[0])), Some(&employees[0]));
    assert_eq!(plan.get(&(classes[0], subjects[1])), Some(&employees[1]));
    assert_eq!(plan.get(&(classes[1], subjects[1])), Some(&employees[1]));

    let raw = format!(" {} , {} , {} ", employees[0], employees[1], employees[0]);
    assert_eq!(parse_employee_ids(&raw)?, vec![employees[0], employees[1]]);
    assert!(parse_employee_ids("  ,  ").is_err());
    assert!(parse_employee_ids("not-a-uuid").is_err());

    let slot1 = Uuid::from_u128(100);
    let slot2 = Uuid::from_u128(101);
    let slot3 = Uuid::from_u128(102);
    let mut blocked = HashMap::new();
    blocked.insert(Day::Monday, HashSet::from([slot1]));

    let inputs: Vec<ClassTimetableInput> = classes
        .iter()
        .enumerate()
        .map(|(ci, &cid)| ClassTimetableInput {
            classroom_id: cid,
            assignments: subjects
                .iter()
                .enumerate()
                .map(|(si, &sid)| ClassAssignmentInput {
                    id: Uuid::from_u128(1000 + (ci as u128) * 10 + (si as u128)),
                    employee_id: plan[&(cid, sid)],
                })
                .collect(),
        })
        .collect();

    let rows_a = build_timetable(&inputs, &TEACHING_DAYS, &[slot1, slot2, slot3], &blocked);
    let rows_b = build_timetable(&inputs, &TEACHING_DAYS, &[slot1, slot2, slot3], &blocked);
    assert_eq!(rows_a, rows_b);
    assert_pure_rows_conflict_free(&inputs, &rows_a, &blocked);
    Ok(())
}

fn assert_pure_rows_conflict_free(
    inputs: &[ClassTimetableInput],
    rows: &[TimetableRow],
    blocked: &HashMap<Day, HashSet<Uuid>>,
) {
    let mut owner = HashMap::new();
    for cls in inputs {
        for a in &cls.assignments {
            owner.insert(a.id, (cls.classroom_id, a.employee_id));
        }
    }
    let mut class_slots = HashSet::new();
    let mut teacher_slots = HashSet::new();
    let mut assignment_days = HashSet::new();
    for row in rows {
        let is_blocked = blocked
            .get(&row.day)
            .is_some_and(|set| set.contains(&row.time_slot_id));
        assert!(!is_blocked);
        let Some(&(classroom_id, employee_id)) = owner.get(&row.assignment_id) else {
            unreachable!();
        };
        assert!(class_slots.insert((classroom_id, row.day, row.time_slot_id)));
        assert!(teacher_slots.insert((employee_id, row.day, row.time_slot_id)));
        assert!(assignment_days.insert((row.assignment_id, row.day)));
    }
}

struct TimetableFixture {
    semester: Uuid,
    blocked_slot: Uuid,
    classroom: Uuid,
    subject: Uuid,
}

async fn setup_subjects(
    pool: &PgPool,
    curriculum_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let mut first_id = Uuid::nil();
    for (idx, (code, name)) in [
        ("MTK", "Matematika"),
        ("IPA", "Ilmu Pengetahuan Alam"),
        ("BIN", "Bahasa Indonesia"),
        ("BIG", "Bahasa Inggris"),
    ]
    .into_iter()
    .enumerate()
    {
        let subj_id: Uuid =
            sqlx::query_scalar("INSERT INTO subjects (code, name) VALUES ($1, $2) RETURNING id")
                .bind(code)
                .bind(name)
                .fetch_one(pool)
                .await?;
        if idx == 0 {
            first_id = subj_id;
        }
        sqlx::query(
            "INSERT INTO curriculum_subjects (curriculum_id, subject_id, hours_per_week, passing_score)
             VALUES ($1, $2, 4, 75)",
        )
        .bind(curriculum_id)
        .bind(subj_id)
        .execute(pool)
        .await?;
    }
    Ok(first_id)
}

async fn setup_classrooms(
    pool: &PgPool,
    year_id: Uuid,
    grade_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    let mut first_id = Uuid::nil();
    for (idx, code) in ["7A", "7B"].into_iter().enumerate() {
        let cid: Uuid = sqlx::query_scalar(
            "INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity)
             VALUES ($1, $2, $3, $3, 32) RETURNING id",
        )
        .bind(year_id)
        .bind(grade_id)
        .bind(code)
        .fetch_one(pool)
        .await?;
        if idx == 0 {
            first_id = cid;
        }
    }
    Ok(first_id)
}

async fn setup_time_slots(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    let lesson_type: Uuid = sqlx::query_scalar(
        "INSERT INTO time_slot_types (code, name, is_lesson, days, default_duration_minutes)
         VALUES ('LESSON', 'Jam Pelajaran', true, ARRAY[]::VARCHAR(16)[], 40) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let ceremony_type: Uuid = sqlx::query_scalar(
        "INSERT INTO time_slot_types (code, name, is_lesson, days, default_duration_minutes)
         VALUES ('CEREMONY', 'Upacara', false, ARRAY['MONDAY']::VARCHAR(16)[], 40) RETURNING id",
    )
    .fetch_one(pool)
    .await?;

    let blocked_slot_id = insert_slot(pool, "Jam 1", (7, 0), (7, 40), 1, lesson_type).await?;
    insert_slot(pool, "Jam 2", (7, 40), (8, 20), 2, lesson_type).await?;
    insert_slot(pool, "Jam 3", (8, 20), (9, 0), 3, lesson_type).await?;
    insert_slot(pool, "Upacara", (7, 0), (7, 40), 4, ceremony_type).await?;
    Ok(blocked_slot_id)
}

async fn setup_timetable_fixture(
    pool: &PgPool,
) -> Result<TimetableFixture, Box<dyn std::error::Error>> {
    let year_id = insert_year(pool, "2025/2026", 2025, true).await?;
    let odd_type = insert_semester_type(pool, "ODD", 1).await?;
    let semester_id = insert_semester(pool, year_id, odd_type, true).await?;
    let grade_id: Uuid =
        sqlx::query_scalar("INSERT INTO grades (level, name) VALUES (7, 'Kelas VII') RETURNING id")
            .fetch_one(pool)
            .await?;
    let curriculum_id: Uuid = sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id, name) VALUES ($1, 'Kurikulum Merdeka') RETURNING id",
    )
    .bind(year_id)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO grade_academic_years (grade_id, academic_year_id, curriculum_id)
         VALUES ($1, $2, $3)",
    )
    .bind(grade_id)
    .bind(year_id)
    .bind(curriculum_id)
    .execute(pool)
    .await?;

    let subject_id = setup_subjects(pool, curriculum_id).await?;
    let classroom_id = setup_classrooms(pool, year_id, grade_id).await?;
    let blocked_slot_id = setup_time_slots(pool).await?;

    Ok(TimetableFixture {
        semester: semester_id,
        blocked_slot: blocked_slot_id,
        classroom: classroom_id,
        subject: subject_id,
    })
}

async fn insert_slot(
    pool: &PgPool,
    name: &str,
    start: (i8, i8),
    end: (i8, i8),
    order: i32,
    type_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let start_t = Time::new(start.0, start.1, 0, 0)?;
    let end_t = Time::new(end.0, end.1, 0, 0)?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO time_slots (name, start_time, end_time, \"order\", type_id)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(name)
    .bind(start_t.to_sqlx())
    .bind(end_t.to_sqlx())
    .bind(order)
    .bind(type_id)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

async fn snapshot_assignments(pool: &PgPool) -> Result<Vec<(Uuid, Uuid, Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, classroom_id, subject_id, employee_id
         FROM teaching_assignments
         WHERE deleted_at IS NULL
         ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await
}

async fn snapshot_schedules(
    pool: &PgPool,
) -> Result<BTreeSet<(Uuid, String, Uuid, Option<String>)>, sqlx::Error> {
    let rows: Vec<(Uuid, String, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT teaching_assignment_id, day, time_slot_id, room
         FROM schedules
         WHERE deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

async fn assert_db_schedule_invariants(pool: &PgPool, blocked_slot_id: Uuid) -> TestResult {
    let teacher_conflicts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
            SELECT ta.employee_id, s.day, s.time_slot_id
            FROM schedules s
            JOIN teaching_assignments ta ON ta.id = s.teaching_assignment_id
            WHERE s.deleted_at IS NULL AND ta.deleted_at IS NULL
            GROUP BY ta.employee_id, s.day, s.time_slot_id
            HAVING COUNT(*) > 1
        ) dup",
    )
    .fetch_one(pool)
    .await?;
    assert_eq!(teacher_conflicts, 0);

    let classroom_conflicts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
            SELECT ta.classroom_id, s.day, s.time_slot_id
            FROM schedules s
            JOIN teaching_assignments ta ON ta.id = s.teaching_assignment_id
            WHERE s.deleted_at IS NULL AND ta.deleted_at IS NULL
            GROUP BY ta.classroom_id, s.day, s.time_slot_id
            HAVING COUNT(*) > 1
        ) dup",
    )
    .fetch_one(pool)
    .await?;
    assert_eq!(classroom_conflicts, 0);

    let blocked_hits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM schedules
         WHERE deleted_at IS NULL AND day = 'MONDAY' AND time_slot_id = $1",
    )
    .bind(blocked_slot_id)
    .fetch_one(pool)
    .await?;
    assert_eq!(blocked_hits, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seed_timetable_pure_algorithms_and_atomic_db_execution(pool: PgPool) -> TestResult {
    assert_blocked_periods_pure();
    assert_plan_and_timetable_pure()?;

    let employee_ids = vec![
        Uuid::from_u128(101),
        Uuid::from_u128(102),
        Uuid::from_u128(103),
        Uuid::from_u128(104),
    ];
    assert!(timetable::run(&pool, &employee_ids).await.is_err());

    let fixture = setup_timetable_fixture(&pool).await?;
    assert!(timetable::run(&pool, &[]).await.is_err());

    let first = timetable::run(&pool, &employee_ids).await?;
    assert_eq!(first.semester_id, fixture.semester);
    assert_eq!(first.classrooms_count, 2);
    assert_eq!(first.subjects_count, 4);
    assert_eq!(first.assignments_created, 8);
    assert_eq!(first.assignments_reassigned, 0);
    assert_eq!(first.assignments_retired, 0);
    assert_eq!(first.assignments_total, 8);
    assert_eq!(first.capacity, 34);
    assert!(first.schedules_created > 0);

    let assignments_1 = snapshot_assignments(&pool).await?;
    let schedules_1 = snapshot_schedules(&pool).await?;
    assert_eq!(assignments_1.len(), 8);
    assert_eq!(schedules_1.len(), first.schedules_created);
    assert_db_schedule_invariants(&pool, fixture.blocked_slot).await?;

    let second = timetable::run(&pool, &employee_ids).await?;
    assert_eq!(second.assignments_created, 0);
    assert_eq!(second.assignments_reassigned, 0);
    assert_eq!(second.assignments_retired, 0);
    assert_eq!(second.assignments_total, 8);
    assert_eq!(second.schedules_created, first.schedules_created);

    let assignments_2 = snapshot_assignments(&pool).await?;
    let schedules_2 = snapshot_schedules(&pool).await?;
    assert_eq!(assignments_1, assignments_2);
    assert_eq!(schedules_1, schedules_2);
    assert_db_schedule_invariants(&pool, fixture.blocked_slot).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn seed_timetable_reconciles_reassignments_and_retires_duplicates(
    pool: PgPool,
) -> TestResult {
    let fixture = setup_timetable_fixture(&pool).await?;
    let old_emp_a = Uuid::from_u128(501);
    let old_emp_b = Uuid::from_u128(502);
    for emp in [old_emp_a, old_emp_b] {
        sqlx::query(
            "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(emp)
        .bind(fixture.classroom)
        .bind(fixture.subject)
        .bind(fixture.semester)
        .execute(&pool)
        .await?;
    }

    let employee_ids = vec![
        Uuid::from_u128(601),
        Uuid::from_u128(602),
        Uuid::from_u128(603),
        Uuid::from_u128(604),
    ];
    let report = timetable::run(&pool, &employee_ids).await?;
    assert_eq!(report.assignments_retired, 1);
    assert_eq!(report.assignments_reassigned, 1);
    assert_eq!(report.assignments_created, 7);
    assert_eq!(report.assignments_total, 8);
    assert_db_schedule_invariants(&pool, fixture.blocked_slot).await?;
    Ok(())
}
