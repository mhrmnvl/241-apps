mod common;

use axum::body::{Body, to_bytes};
use axum::http::header::CACHE_CONTROL;
use axum::http::{Request, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PATHS: [&str; 3] = [
    "/academic-public/achievements",
    "/academic-public/timetable",
    "/academic-public/calendar",
];

async fn read_as_visitor(pool: &PgPool, path: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let router = TestApp::new(pool.clone()).router;
    let response = router
        .oneshot(Request::get(path).body(Body::empty())?)
        .await?;
    assert_eq!(response.status(), StatusCode::OK, "{path}");
    assert_eq!(response.headers()[CACHE_CONTROL], "public, max-age=60");
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await?)?;
    Ok(body["data"].clone())
}

async fn run(pool: &PgPool, statements: &'static str) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(statements).execute(pool).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_school_without_data_shows_empty_lists(pool: PgPool) -> TestResult {
    for path in PATHS {
        assert_eq!(read_as_visitor(&pool, path).await?, json!([]), "{path}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_unmarked_achievement_is_private(pool: PgPool) -> TestResult {
    run(
        &pool,
        "INSERT INTO student_achievements (enrollment_id, semester_id, name)
         VALUES (gen_random_uuid(), gen_random_uuid(), 'Private pupil name')",
    )
    .await?;
    assert_eq!(read_as_visitor(&pool, PATHS[0]).await?, json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn only_an_achievement_editor_can_publish_a_batch(pool: PgPool) -> TestResult {
    use axum::http::Method;
    use uuid::Uuid;

    let app = TestApp::new(pool.clone());
    app.identity.grant("reader", &["achievements.read"]).await;
    app.identity.grant("editor", &["achievements.update"]).await;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO student_achievements (enrollment_id, semester_id, name)
         SELECT gen_random_uuid(), gen_random_uuid(), name
         FROM (VALUES ('Team A'), ('Team B')) AS teams (name) RETURNING id",
    )
    .fetch_all(&pool)
    .await?;
    for (actor, selected, mark, expected, public_count) in [
        ("editor", vec![], true, StatusCode::BAD_REQUEST, 0),
        ("reader", ids.clone(), true, StatusCode::FORBIDDEN, 0),
        (
            "editor",
            vec![ids[0], Uuid::new_v4()],
            true,
            StatusCode::NOT_FOUND,
            0,
        ),
        (
            "editor",
            vec![ids[0], ids[0], ids[1]],
            true,
            StatusCode::NO_CONTENT,
            2,
        ),
        ("editor", ids, false, StatusCode::NO_CONTENT, 0),
    ] {
        let (status, _) = app
            .bearer(
                Method::PATCH,
                "/achievements/bulk",
                actor,
                Some(json!({ "ids": selected, "isPublic": mark })),
            )
            .await?;
        assert_eq!(status, expected, "{actor} {selected:?} {mark}");
        assert_eq!(
            read_as_visitor(&pool, PATHS[0])
                .await?
                .as_array()
                .ok_or("list")?
                .len(),
            public_count
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_achievement_of_a_team_is_one_row_without_pupils(pool: PgPool) -> TestResult {
    run(
        &pool,
        "INSERT INTO competition_fields (name) VALUES ('Bola');
         INSERT INTO competition_levels (name) VALUES ('Antarkota');
         INSERT INTO student_achievements
           (enrollment_id, semester_id, name, field_id, level_id, rank, achieved_on, deleted_at, is_public)
         SELECT gen_random_uuid(), gen_random_uuid(), entry.name,
                CASE WHEN known THEN f.id END, CASE WHEN known THEN l.id END,
                entry.rank, day::date, CASE WHEN gone THEN now() END, published
         FROM competition_fields f, competition_levels l, (VALUES
           ('FUTSAL CUP', true, 'JUARA 1', '2026-10-02', false, false),
           ('futsal cup ', true, 'juara 1', '2026-10-02', false, true),
           ('Futsal Cup', true, 'Juara 1', '2026-10-02', false, true),
           ('Futsal Cup', true, 'Juara 2', '2026-10-02', false, true),
           ('Lomba Pidato', false, NULL, NULL, false, true),
           ('Dihapus', true, 'Juara 1', '2026-11-01', true, true),
           ('Olimpiade IPA', true, 'Juara 3', '2026-11-20', false, true)
         ) AS entry (name, known, rank, day, gone, published)
         WHERE f.name = 'Bola' AND l.name = 'Antarkota'",
    )
    .await?;
    let row = |name: &str, rank: &str, day: &str| {
        json!({ "name": name, "fieldName": "Bola", "levelName": "Antarkota",
                "rank": rank, "achievedOn": day })
    };
    assert_eq!(
        read_as_visitor(&pool, PATHS[0]).await?,
        json!([
            row("Olimpiade IPA", "Juara 3", "2026-11-20"),
            row("Futsal Cup", "Juara 1", "2026-10-02"),
            row("Futsal Cup", "Juara 2", "2026-10-02"),
            { "name": "Lomba Pidato", "fieldName": null, "levelName": null,
              "rank": null, "achievedOn": null },
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_sixty_newest_achievements_go_out(pool: PgPool) -> TestResult {
    run(
        &pool,
        "INSERT INTO student_achievements (enrollment_id, semester_id, name, achieved_on, is_public)
         SELECT gen_random_uuid(), gen_random_uuid(), 'Lomba ' || n, DATE '2026-01-01' + n, true
         FROM generate_series(1, 61) AS n",
    )
    .await?;
    let rows = read_as_visitor(&pool, PATHS[0]).await?;
    let names: Vec<&Value> = rows.as_array().ok_or("list")?.iter().collect();
    assert_eq!(names.len(), 60);
    assert_eq!(names[0]["name"], "Lomba 61");
    assert_eq!(names[59]["name"], "Lomba 2");
    Ok(())
}

const TIMETABLE: &str = "
    INSERT INTO academic_years (name, start_year, is_active)
      VALUES ('2026/2027', 2026, true), ('2025/2026', 2025, false);
    INSERT INTO semester_types (code, name, sequence)
      VALUES ('ODD', 'Ganjil', 1), ('EVEN', 'Genap', 2);
    INSERT INTO semesters (academic_year_id, type_id, is_active)
      SELECT y.id, t.id, y.is_active AND t.code = 'ODD' FROM academic_years y, semester_types t;
    INSERT INTO grades (level, name) VALUES (7, 'VII'), (8, 'VIII');
    INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active)
      SELECT y.id, g.id, c.code, c.name, 32, c.active
      FROM academic_years y, grades g, (VALUES
        ('VIII', 'VIII-A', NULL, true), ('VII', 'VII-B', 'Tahfidz', true),
        ('VII', 'VII-C', NULL, true), ('VII', 'VII-Z', NULL, false)
      ) AS c (grade, code, name, active)
      WHERE y.is_active AND g.name = c.grade;
    INSERT INTO subjects (name) VALUES ('Fikih'), ('Matematika');
    INSERT INTO time_slot_types (code, name, is_lesson, days) VALUES
      ('LESSON', 'Pelajaran', true, '{}'), ('BREAK', 'Istirahat', false, '{}'),
      ('FLAG', 'Upacara', false, '{MONDAY}');
    INSERT INTO time_slots (name, start_time, end_time, \"order\", type_id, deleted_at)
      SELECT s.name, s.opens::time, s.closes::time, s.place, t.id,
             CASE WHEN s.gone THEN now() END
      FROM time_slot_types t, (VALUES
        ('LESSON', 'Jam 1', '07:00', '07:40', 1, false),
        ('LESSON', 'Jam 2', '07:40', '08:20', 2, false),
        ('LESSON', 'Jam 3', '08:40', '09:20', 3, false),
        ('BREAK', 'Istirahat', '08:20', '08:40', 1, false),
        ('BREAK', 'Istirahat Lama', '09:20', '09:40', 2, true),
        ('FLAG', 'Upacara Bendera', '07:00', '07:40', 1, false)
      ) AS s (kind, name, opens, closes, place, gone)
      WHERE t.code = s.kind;
    INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
      SELECT teacher.id, c.id, s.id, sem.id
      FROM classrooms c, subjects s, semesters sem,
           (VALUES (gen_random_uuid()), (gen_random_uuid())) AS teacher (id);
    INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room, deleted_at)
      SELECT ta.id, ts.id, plan.day, 'Ruang 9', CASE WHEN plan.gone THEN now() END
      FROM (VALUES
        ('VIII-A', 'Matematika', 'TUESDAY', 'Jam 1', false),
        ('VII-B', 'Fikih', 'TUESDAY', 'Jam 3', false),
        ('VII-B', 'Matematika', 'TUESDAY', 'Jam 1', false),
        ('VII-B', 'Matematika', 'MONDAY', 'Jam 1', false),
        ('VII-B', 'Fikih', 'MONDAY', 'Jam 2', false),
        ('VII-B', 'Fikih', 'FRIDAY', 'Jam 1', true),
        ('VII-Z', 'Fikih', 'MONDAY', 'Jam 2', false)
      ) AS plan (class, subject, day, slot, gone)
      JOIN classrooms c ON c.code = plan.class
      JOIN subjects s ON s.name = plan.subject
      JOIN time_slots ts ON ts.name = plan.slot
      JOIN teaching_assignments ta ON ta.classroom_id = c.id AND ta.subject_id = s.id
      JOIN semesters sem ON sem.id = ta.semester_id AND sem.is_active;
    INSERT INTO schedules (teaching_assignment_id, time_slot_id, day)
      SELECT ta.id, ts.id, 'SATURDAY'
      FROM teaching_assignments ta
      JOIN semesters sem ON sem.id = ta.semester_id AND NOT sem.is_active
      JOIN time_slots ts ON ts.name = 'Jam 1'";

fn slot(order: i32, start: &str, end: &str, name: &str, is_lesson: bool) -> Value {
    json!({ "order": order, "startTime": start, "endTime": end, "name": name, "isLesson": is_lesson })
}

#[sqlx::test(migrations = "./migrations")]
async fn the_timetable_shows_the_lessons_and_breaks_of_each_class(pool: PgPool) -> TestResult {
    run(&pool, TIMETABLE).await?;
    assert_eq!(
        read_as_visitor(&pool, PATHS[1]).await?,
        json!([
            { "classroomName": "VII-B (Tahfidz)", "days": [
                { "day": "MONDAY", "slots": [
                    slot(1, "07:00", "07:40", "Upacara Bendera", false),
                    slot(2, "07:40", "08:20", "Fikih", true),
                    slot(3, "08:20", "08:40", "Istirahat", false),
                ] },
                { "day": "TUESDAY", "slots": [
                    slot(1, "07:00", "07:40", "Matematika", true),
                    slot(2, "08:20", "08:40", "Istirahat", false),
                    slot(3, "08:40", "09:20", "Fikih", true),
                ] },
            ] },
            { "classroomName": "VIII-A", "days": [
                { "day": "TUESDAY", "slots": [
                    slot(1, "07:00", "07:40", "Matematika", true),
                    slot(2, "08:20", "08:40", "Istirahat", false),
                ] },
            ] },
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_calendar_shows_only_marked_entries_of_the_active_year(pool: PgPool) -> TestResult {
    run(
        &pool,
        "INSERT INTO academic_years (name, start_year, is_active)
           VALUES ('2026/2027', 2026, true), ('2025/2026', 2025, false);
         INSERT INTO semester_types (code, name, sequence) VALUES ('EVEN', 'Genap', 2);
         INSERT INTO semesters (academic_year_id, type_id, start_date)
           SELECT y.id, t.id, DATE '2027-01-04' FROM academic_years y, semester_types t
           WHERE y.is_active;
         INSERT INTO academic_calendar_types (name) VALUES ('Kegiatan');
         INSERT INTO academic_calendars
           (academic_year_id, type_id, title, start_date, end_date, start_time, end_time,
            description, is_public, deleted_at)
         SELECT y.id, t.id, title, first::date, last::date, opens::time, closes::time,
                'Catatan dalam', marked, CASE WHEN gone THEN now() END
         FROM academic_calendar_types t, (VALUES
           (true, 'Pembagian Rapor', '2026-12-19', '2026-12-19', '08:00', '11:00', true, false),
           (true, 'Pekan Olahraga', '2026-12-14', '2026-12-15', NULL, NULL, true, false),
           (true, 'Rapat Guru', '2026-12-16', '2026-12-16', NULL, NULL, false, false),
           (true, 'Dibatalkan', '2026-12-17', '2026-12-17', NULL, NULL, true, true),
           (true, 'Sebelum Tahun Ini', '2026-06-29', '2026-06-30', NULL, NULL, true, false),
           (true, 'Melewati Awal Tahun', '2026-06-30', '2026-07-01', NULL, NULL, true, false),
           (false, 'Tahun Lalu', '2026-12-18', '2026-12-18', NULL, NULL, true, false)
         ) AS entry (now_active, title, first, last, opens, closes, marked, gone)
         JOIN academic_years y ON y.is_active = entry.now_active",
    )
    .await?;
    let whole_day = |title: &str, first: &str, last: &str| {
        json!({ "title": title, "typeName": "Kegiatan", "startDate": first, "endDate": last,
                "startTime": null, "endTime": null })
    };
    let calendar = json!([
        whole_day("Melewati Awal Tahun", "2026-06-30", "2026-07-01"),
        whole_day("Pekan Olahraga", "2026-12-14", "2026-12-15"),
        { "title": "Pembagian Rapor", "typeName": "Kegiatan", "startDate": "2026-12-19",
          "endDate": "2026-12-19", "startTime": "08:00", "endTime": "11:00" },
    ]);
    assert_eq!(read_as_visitor(&pool, PATHS[2]).await?, calendar);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_summary_for_the_portal_holds_the_same_lists(pool: PgPool) -> TestResult {
    run(&pool, TIMETABLE).await?;
    run(
        &pool,
        "INSERT INTO student_achievements (enrollment_id, semester_id, name, is_public)
           VALUES (gen_random_uuid(), gen_random_uuid(), 'Futsal Cup', true);
         INSERT INTO academic_calendar_types (name) VALUES ('Kegiatan');
         INSERT INTO academic_calendars
           (academic_year_id, type_id, title, start_date, end_date, is_public)
           SELECT y.id, t.id, 'Pekan Olahraga', '2026-12-14', '2026-12-15', true
           FROM academic_years y, academic_calendar_types t WHERE y.is_active",
    )
    .await?;
    let (_, summary) = TestApp::new(pool.clone())
        .internal(axum::http::Method::GET, "/academic-public/summary", None)
        .await?;
    for (path, field) in PATHS
        .into_iter()
        .zip(["achievements", "timetable", "calendar"])
    {
        let list = read_as_visitor(&pool, path).await?;
        assert_ne!(list, json!([]), "{field}");
        assert_eq!(summary["data"][field], list, "{field}");
    }
    Ok(())
}
