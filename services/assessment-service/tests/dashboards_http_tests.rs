mod common;
#[path = "dashboards_http_tests/helpers.rs"]
mod helpers;

use std::sync::atomic::Ordering;

use assessment_service::openapi::build_openapi_document;
use assessment_service::platform::academic_lookup::{
    AcademicSettingSummary, SemesterSummary, SemesterTypeCode, SupervisedClassroom, TeachingLoad,
    TimetableLesson,
};
use axum::http::{Method, StatusCode};
use common::{MockIdentityPort, TestResult, send_json};
use helpers::{
    DashboardsWorld, ScoreSeed, day_name, insert_attendance, insert_item, insert_report_card,
    insert_score, make_assignment, make_classroom, make_enrollment, make_profile, make_semester,
    non_sunday_tz, setup_app_with_tz, weekday_num,
};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use platform_core::time::jakarta_tz;
use platform_core::time::today_jakarta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[test]
fn openapi_registers_dashboards_operations() -> TestResult {
    let doc = build_openapi_document();
    let val = serde_json::to_value(&doc)?;
    assert_eq!(
        val.pointer("/paths/~1dashboards~1me/get/tags/0"),
        Some(&json!("Dashboards"))
    );
    assert_eq!(
        val.pointer("/paths/~1dashboards~1institution/get/tags/0"),
        Some(&json!("Dashboards"))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_and_permission_guards(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let identity = MockIdentityPort::new()
        .with_user("own", user_id, &["dashboards.read-own"])
        .with_user("inst", user_id, &["dashboards.read"]);
    let ctx = setup_app_with_tz(pool, DashboardsWorld::default(), identity, jakarta_tz()).await?;
    let cases = [
        ("/dashboards/me", None, StatusCode::UNAUTHORIZED),
        ("/dashboards/institution", None, StatusCode::UNAUTHORIZED),
        ("/dashboards/me", Some("inst"), StatusCode::FORBIDDEN),
        (
            "/dashboards/institution",
            Some("own"),
            StatusCode::FORBIDDEN,
        ),
        ("/dashboards/me", Some("own"), StatusCode::OK),
        ("/dashboards/institution", Some("inst"), StatusCode::OK),
    ];
    for (uri, tok, expected) in cases {
        assert_eq!(
            send_json(&ctx.app, Method::GET, uri, tok, None, None)
                .await?
                .0,
            expected
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_neither_student_nor_employee_and_jakarta_holiday_flag(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let today = today_jakarta(&jakarta_tz());
    let today_wd = weekday_num(today);

    let world = DashboardsWorld {
        active_semester: Some(make_semester(sem_id, "Ganjil")),
        setting: Some(AcademicSettingSummary {
            default_passing_score: Some(75),
            weekly_holidays: vec![today_wd],
            school_name: None,
            school_address: None,
        }),
        ..DashboardsWorld::default()
    };
    let identity = MockIdentityPort::new().with_user("u", user_id, &["dashboards.read-own"]);
    let ctx = setup_app_with_tz(pool.clone(), world, identity, jakarta_tz()).await?;

    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/me",
        Some("u"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({
            "semester": { "id": sem_id, "name": "Ganjil", "academicYearName": "2026/2027" },
            "today": { "date": today.to_string(), "isWeeklyHoliday": true },
            "student": null,
            "employee": null,
        })
    );
    assert_eq!(ctx.counters.enrolled_active.load(Ordering::SeqCst), 0);
    assert_eq!(ctx.counters.teaching_load.load(Ordering::SeqCst), 0);

    let world2 = DashboardsWorld {
        active_semester: Some(make_semester(sem_id, "Ganjil")),
        setting: Some(AcademicSettingSummary {
            default_passing_score: Some(75),
            weekly_holidays: vec![(today_wd + 1) % 7],
            school_name: None,
            school_address: None,
        }),
        ..DashboardsWorld::default()
    };
    let id2 = MockIdentityPort::new().with_user("u", user_id, &["dashboards.read-own"]);
    let ctx2 = setup_app_with_tz(pool, world2, id2, jakarta_tz()).await?;
    let (_, body2) = send_json(
        &ctx2.app,
        Method::GET,
        "/dashboards/me",
        Some("u"),
        None,
        None,
    )
    .await?;
    assert_eq!(body2["data"]["today"]["isWeeklyHoliday"], json!(false));
    Ok(())
}

struct StudentFixtureIds {
    sem: Uuid,
    sem_old: Uuid,
    cls: Uuid,
    enr: Uuid,
    enr_old: Uuid,
    ta: Uuid,
    teacher_user: Uuid,
    lesson: Uuid,
    newest_score: Uuid,
    adjusted_score: Uuid,
    published_rc: Uuid,
}

impl StudentFixtureIds {
    fn new() -> Self {
        Self {
            sem: Uuid::new_v4(),
            sem_old: Uuid::new_v4(),
            cls: Uuid::new_v4(),
            enr: Uuid::new_v4(),
            enr_old: Uuid::new_v4(),
            ta: Uuid::new_v4(),
            teacher_user: Uuid::new_v4(),
            lesson: Uuid::new_v4(),
            newest_score: Uuid::new_v4(),
            adjusted_score: Uuid::new_v4(),
            published_rc: Uuid::new_v4(),
        }
    }
}

fn make_lesson(id: Uuid, teacher_user: Uuid) -> TimetableLesson {
    TimetableLesson {
        id,
        start_time: "07:00".to_owned(),
        end_time: "08:20".to_owned(),
        order: 1,
        subject_name: "Matematika".to_owned(),
        classroom_code: "VIII-A".to_owned(),
        classroom_grade_name: Some("Kelas 8".to_owned()),
        employee_user_id: Some(teacher_user),
        room: Some("R-08".to_owned()),
    }
}

fn build_student_world(tz: &TimeZone, user_id: Uuid, ids: &StudentFixtureIds) -> DashboardsWorld {
    let stu_id = Uuid::new_v4();
    let day = day_name(today_jakarta(tz)).to_owned();
    let mut world = DashboardsWorld {
        active_semester: Some(make_semester(ids.sem, "Ganjil")),
        ..DashboardsWorld::default()
    };
    world.student_by_user.insert(user_id, stu_id);
    world.enrollments.extend([
        make_enrollment(ids.enr, stu_id, ids.cls, ids.sem),
        make_enrollment(ids.enr_old, stu_id, ids.cls, ids.sem_old),
    ]);
    world.classrooms.insert(
        ids.cls,
        make_classroom(ids.cls, Some("VIII-A"), Some("Kelas VIII A")),
    );
    world.semesters.insert(
        ids.sem_old,
        SemesterSummary {
            id: ids.sem_old,
            type_code: SemesterTypeCode::Even,
            type_name: Some("Genap".to_owned()),
            academic_year_name: Some("2025/2026".to_owned()),
        },
    );
    world.assignments.push(make_assignment(
        ids.ta,
        Uuid::new_v4(),
        ids.cls,
        ids.sem,
        "Matematika",
        "VIII-A",
    ));
    world.profiles.insert(
        ids.teacher_user,
        make_profile(ids.teacher_user, "Ustadzah Siti"),
    );
    world.classroom_lessons.insert(
        (ids.cls, day),
        vec![make_lesson(ids.lesson, ids.teacher_user)],
    );
    world
}

async fn seed_student_attendance(pool: &PgPool, tz: &TimeZone, enr_id: Uuid) -> TestResult {
    let today = today_jakarta(tz);
    let rows = [
        ("PRESENT", false),
        ("PRESENT", false),
        ("LATE", false),
        ("EXCUSED", false),
        ("SICK", false),
        ("ABSENT", false),
        ("PRESENT", true),
    ];
    for (idx, (status, deleted)) in rows.into_iter().enumerate() {
        let date = today.saturating_sub(jiff::Span::new().days(i64::try_from(idx).unwrap_or(0)));
        insert_attendance(pool, enr_id, Some(Uuid::new_v4()), date, status, deleted).await?;
    }
    Ok(())
}

async fn seed_student_scores_and_cards(pool: &PgPool, ids: &StudentFixtureIds) -> TestResult {
    let base_ts = Timestamp::now() - SignedDuration::from_hours(10);
    for i in 1_u32..=7 {
        let item_id = Uuid::new_v4();
        insert_item(pool, item_id, ids.ta, &format!("UH {i}"), 50.0, false).await?;
        let id = match i {
            7 => ids.newest_score,
            6 => ids.adjusted_score,
            _ => Uuid::new_v4(),
        };
        insert_score(
            pool,
            ScoreSeed {
                id,
                enrollment_id: ids.enr,
                item_id,
                score: Some(40.0),
                adjusted: (i == 6).then_some(48.0),
                updated_at: base_ts + SignedDuration::from_mins(i64::from(i) * 10),
                deleted: false,
            },
        )
        .await?;
    }
    let now = Timestamp::now();
    for (name, score, deleted) in [("Deleted", Some(99.0), true), ("Unscored", None, false)] {
        let item_id = Uuid::new_v4();
        insert_item(pool, item_id, ids.ta, name, 100.0, false).await?;
        let seed = ScoreSeed {
            id: Uuid::new_v4(),
            enrollment_id: ids.enr,
            item_id,
            score,
            adjusted: None,
            updated_at: now,
            deleted,
        };
        insert_score(pool, seed).await?;
    }
    insert_report_card(pool, ids.published_rc, ids.enr_old, true, base_ts, false).await?;
    insert_report_card(pool, Uuid::new_v4(), ids.enr, false, now, false).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_student_only_lessons_attendance_scores_cap_5_and_report_card(
    pool: PgPool,
) -> TestResult {
    let tz = non_sunday_tz();
    let user_id = Uuid::new_v4();
    let ids = StudentFixtureIds::new();
    let world = build_student_world(&tz, user_id, &ids);
    seed_student_attendance(&pool, &tz, ids.enr).await?;
    seed_student_scores_and_cards(&pool, &ids).await?;
    let identity = MockIdentityPort::new().with_user("stu", user_id, &["dashboards.read-own"]);
    let ctx = setup_app_with_tz(pool, world, identity, tz).await?;

    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/me",
        Some("stu"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["employee"], Value::Null);
    let stu = &data["student"];
    assert_eq!(
        stu["classroom"],
        json!({ "id": ids.cls, "code": "VIII-A", "name": "Kelas VIII A" })
    );
    assert_eq!(
        stu["todayLessons"],
        json!([{
            "id": ids.lesson,
            "startTime": "07:00",
            "endTime": "08:20",
            "subjectName": "Matematika",
            "classroomCode": null,
            "classroomGradeName": null,
            "employeeName": "Ustadzah Siti",
            "room": "R-08"
        }])
    );
    assert_eq!(
        stu["attendance"],
        json!({ "present": 2, "absent": 1, "late": 1, "excused": 1, "sick": 1 })
    );
    let scores = stu["latestScores"].as_array().ok_or("latestScores array")?;
    assert_eq!(scores.len(), 5);
    assert_eq!(scores[0]["id"], json!(ids.newest_score));
    assert_eq!(scores[0]["assessmentName"], json!("UH 7"));
    assert_eq!(scores[0]["subjectName"], json!("Matematika"));
    assert_eq!(scores[0]["score"], json!(40.0));
    assert_eq!(scores[0]["maxScore"], json!(50.0));
    assert_eq!(scores[1]["id"], json!(ids.adjusted_score));
    assert_eq!(scores[1]["score"], json!(48.0));
    assert_eq!(
        stu["latestReportCard"],
        json!({ "id": ids.published_rc, "semesterName": "Genap" })
    );
    Ok(())
}

async fn seed_employee_ungraded(pool: &PgPool, ta_a: Uuid, ta_empty: Uuid) -> TestResult {
    let now = Timestamp::now();
    for i in 1_u32..=7 {
        let item_id = Uuid::new_v4();
        insert_item(pool, item_id, ta_a, &format!("Item 0{i}"), 100.0, false).await?;
        if i == 1 {
            for (score, adj, del) in [(None, Some(80.0), false), (Some(70.0), None, true)] {
                let seed = ScoreSeed {
                    id: Uuid::new_v4(),
                    enrollment_id: Uuid::new_v4(),
                    item_id,
                    score,
                    adjusted: adj,
                    updated_at: now,
                    deleted: del,
                };
                insert_score(pool, seed).await?;
            }
        }
    }
    let full_item = Uuid::new_v4();
    insert_item(pool, full_item, ta_a, "Item 00 Full", 100.0, false).await?;
    for _ in 0..2 {
        let seed = ScoreSeed {
            id: Uuid::new_v4(),
            enrollment_id: Uuid::new_v4(),
            item_id: full_item,
            score: Some(90.0),
            adjusted: None,
            updated_at: now,
            deleted: false,
        };
        insert_score(pool, seed).await?;
    }
    insert_item(pool, Uuid::new_v4(), ta_a, "Item 00 Deleted", 100.0, true).await?;
    insert_item(
        pool,
        Uuid::new_v4(),
        ta_empty,
        "Item 00 Empty",
        100.0,
        false,
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_employee_only_lessons_load_supervised_and_ungraded_cap_5(pool: PgPool) -> TestResult {
    let tz = non_sunday_tz();
    let (user_id, emp_id, sem_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (cls_a, cls_empty, ta_a, ta_empty, lesson_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = DashboardsWorld {
        active_semester: Some(make_semester(sem_id, "Ganjil")),
        ..DashboardsWorld::default()
    };
    world.employee_by_user.insert(user_id, emp_id);
    world.teaching_loads.insert(
        (emp_id, sem_id),
        TeachingLoad {
            classroom_count: 3,
            subject_count: 2,
        },
    );
    world.supervised_classrooms.insert(
        (emp_id, sem_id),
        vec![SupervisedClassroom {
            id: cls_a,
            code: "VII-A".to_owned(),
            name: Some("Kelas VII A".to_owned()),
            grade_id: None,
            grade_name: None,
            grade_level: Some(7),
        }],
    );
    world.classroom_counts.insert((cls_a, sem_id), 2);
    world.classroom_counts.insert((cls_empty, sem_id), 0);
    world
        .assignments
        .push(make_assignment(ta_a, emp_id, cls_a, sem_id, "IPA", "VII-A"));
    world.assignments.push(make_assignment(
        ta_empty, emp_id, cls_empty, sem_id, "IPA", "VII-Z",
    ));
    world.employee_lessons.insert(
        (emp_id, day_name(today_jakarta(&tz)).to_owned()),
        vec![TimetableLesson {
            id: lesson_id,
            start_time: "08:20".to_owned(),
            end_time: "09:40".to_owned(),
            order: 2,
            subject_name: "IPA".to_owned(),
            classroom_code: "VII-A".to_owned(),
            classroom_grade_name: Some("Kelas 7".to_owned()),
            employee_user_id: Some(user_id),
            room: None,
        }],
    );
    seed_employee_ungraded(&pool, ta_a, ta_empty).await?;
    sqlx::query("INSERT INTO score_submissions (teaching_assignment_id) VALUES ($1)")
        .bind(ta_a)
        .execute(&pool)
        .await?;

    let identity = MockIdentityPort::new().with_user("emp", user_id, &["dashboards.read-own"]);
    let ctx = setup_app_with_tz(pool, world, identity, tz).await?;
    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/me",
        Some("emp"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["student"], Value::Null);
    let emp = &body["data"]["employee"];
    assert_eq!(
        emp["todayLessons"],
        json!([{
            "id": lesson_id,
            "startTime": "08:20",
            "endTime": "09:40",
            "subjectName": "IPA",
            "classroomCode": "VII-A",
            "classroomGradeName": "Kelas 7",
            "employeeName": null,
            "room": null
        }])
    );
    assert_eq!(ctx.counters.profile_batch.load(Ordering::SeqCst), 0);
    assert_eq!(
        emp["load"],
        json!({ "classroomCount": 3, "subjectCount": 2 })
    );
    assert_eq!(
        emp["supervisedClassrooms"],
        json!([{ "id": cls_a, "code": "VII-A", "name": "Kelas VII A", "studentCount": 2 }])
    );
    let ungraded = emp["ungradedAssessments"]
        .as_array()
        .ok_or("ungraded array")?;
    assert_eq!(ungraded.len(), 5);
    assert_eq!(emp["ungradedTotal"], json!(7));
    assert_eq!(emp["unsubmittedCount"], json!(1));
    assert_eq!(ungraded[0]["name"], json!("Item 01"));
    assert_eq!(ungraded[0]["gradedCount"], json!(1));
    assert_eq!(ungraded[0]["studentCount"], json!(2));
    assert_eq!(ungraded[4]["name"], json!("Item 05"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_dual_student_and_employee_with_active_semester(pool: PgPool) -> TestResult {
    let (user_id, stu_id, emp_id, sem_id, cls_id, enr_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = DashboardsWorld {
        active_semester: Some(make_semester(sem_id, "Ganjil")),
        ..DashboardsWorld::default()
    };
    world.student_by_user.insert(user_id, stu_id);
    world.employee_by_user.insert(user_id, emp_id);
    world
        .enrollments
        .push(make_enrollment(enr_id, stu_id, cls_id, sem_id));
    world
        .classrooms
        .insert(cls_id, make_classroom(cls_id, Some("IX-A"), None));
    world.teaching_loads.insert(
        (emp_id, sem_id),
        TeachingLoad {
            classroom_count: 4,
            subject_count: 2,
        },
    );
    let identity = MockIdentityPort::new().with_user("dual", user_id, &["dashboards.read-own"]);
    let ctx = setup_app_with_tz(pool, world, identity, jakarta_tz()).await?;
    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/me",
        Some("dual"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        body["data"]["student"]["classroom"],
        json!({ "id": cls_id, "code": "IX-A", "name": null })
    );
    assert_eq!(
        body["data"]["employee"]["load"],
        json!({ "classroomCount": 4, "subjectCount": 2 })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_dual_student_employee_and_between_semesters(pool: PgPool) -> TestResult {
    let (user_id, stu_id, emp_id, sem_old, cls_id, enr_old, rc_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = DashboardsWorld::default();
    world.student_by_user.insert(user_id, stu_id);
    world.employee_by_user.insert(user_id, emp_id);
    world
        .enrollments
        .push(make_enrollment(enr_old, stu_id, cls_id, sem_old));
    world.semesters.insert(
        sem_old,
        SemesterSummary {
            id: sem_old,
            type_code: SemesterTypeCode::Odd,
            type_name: Some("Ganjil".to_owned()),
            academic_year_name: None,
        },
    );
    insert_report_card(&pool, rc_id, enr_old, true, Timestamp::now(), false).await?;

    let identity = MockIdentityPort::new().with_user("both", user_id, &["dashboards.read-own"]);
    let ctx = setup_app_with_tz(pool, world, identity, jakarta_tz()).await?;
    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/me",
        Some("both"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["semester"], Value::Null);
    assert_eq!(body["data"]["student"]["classroom"], Value::Null);
    assert_eq!(
        body["data"]["student"]["attendance"],
        json!({ "present": 0, "absent": 0, "late": 0, "excused": 0, "sick": 0 })
    );
    assert_eq!(
        body["data"]["student"]["latestReportCard"],
        json!({ "id": rc_id, "semesterName": "Ganjil" })
    );
    assert_eq!(
        body["data"]["employee"]["load"],
        json!({ "classroomCount": 0, "subjectCount": 0 })
    );
    assert_eq!(body["data"]["employee"]["supervisedClassrooms"], json!([]));
    assert_eq!(body["data"]["employee"]["ungradedAssessments"], json!([]));
    assert_eq!(body["data"]["employee"]["ungradedTotal"], json!(0));
    assert_eq!(body["data"]["employee"]["unsubmittedCount"], json!(0));
    Ok(())
}

async fn seed_institution_scores(
    pool: &PgPool,
    tas: [Uuid; 4],
    active_enrs: &[Uuid],
    old_enr: Uuid,
) -> TestResult {
    let now = Timestamp::now();
    let (i1, i2, i3, i_old) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    for (id, ta, name, del) in [
        (i1, tas[0], "UH 1", false),
        (i2, tas[1], "UH 2", false),
        (Uuid::new_v4(), tas[0], "Del", true),
        (i3, tas[2], "UH 1", false),
        (i_old, tas[3], "Old", false),
    ] {
        insert_item(pool, id, ta, name, 100.0, del).await?;
    }
    let rows = [
        (active_enrs[0], i1, Some(80.0), None, false),
        (active_enrs[1], i1, None, Some(85.0), false),
        (active_enrs[2], i1, None, None, false),
        (active_enrs[3], i1, Some(70.0), None, true),
        (active_enrs[0], i2, Some(90.0), None, false),
        (active_enrs[1], i2, Some(90.0), None, false),
        (active_enrs[2], i2, Some(90.0), None, false),
        (active_enrs[3], i2, Some(90.0), None, false),
        (old_enr, i_old, Some(90.0), None, false),
    ];
    for (enr, item_id, score, adjusted, deleted) in rows {
        let seed = ScoreSeed {
            id: Uuid::new_v4(),
            enrollment_id: enr,
            item_id,
            score,
            adjusted,
            updated_at: now,
            deleted,
        };
        insert_score(pool, seed).await?;
    }
    Ok(())
}

async fn seed_institution_attendance_and_cards(
    pool: &PgPool,
    active_enrs: &[Uuid],
    old_enr: Uuid,
) -> TestResult {
    let today = today_jakarta(&jakarta_tz());
    let yesterday = today.yesterday()?;
    let att_rows = [
        (active_enrs[0], today, "PRESENT", false),
        (active_enrs[0], today, "PRESENT", false),
        (active_enrs[1], today, "LATE", false),
        (active_enrs[2], today, "EXCUSED", false),
        (active_enrs[2], today, "EXCUSED", false),
        (active_enrs[3], today, "SICK", false),
        (active_enrs[4], today, "ABSENT", false),
        (Uuid::new_v4(), today, "PRESENT", true),
        (Uuid::new_v4(), yesterday, "PRESENT", false),
    ];
    for (enr, date, status, deleted) in att_rows {
        insert_attendance(pool, enr, Some(Uuid::new_v4()), date, status, deleted).await?;
    }
    let now = Timestamp::now();
    let cards = [
        (active_enrs[0], true, false),
        (active_enrs[1], true, false),
        (active_enrs[2], false, false),
        (active_enrs[3], false, false),
        (active_enrs[4], false, false),
        (active_enrs[5], true, true),
        (old_enr, true, false),
    ];
    for (enr, pub_flag, deleted) in cards {
        insert_report_card(pool, Uuid::new_v4(), enr, pub_flag, now, deleted).await?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn institution_single_batch_completeness_attendance_distinct_and_cards(
    pool: PgPool,
) -> TestResult {
    let (sem, sem_old, cls_7b, cls_7a, cls_old) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let tas = [
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    ];
    let active_enrs: Vec<Uuid> = (0..6).map(|_| Uuid::new_v4()).collect();
    let old_enr = Uuid::new_v4();

    let mut world = DashboardsWorld {
        active_semester: Some(make_semester(sem, "Ganjil")),
        ..DashboardsWorld::default()
    };
    world.assignments.extend([
        make_assignment(tas[0], Uuid::new_v4(), cls_7b, sem, "MTK", "7B"),
        make_assignment(tas[1], Uuid::new_v4(), cls_7b, sem, "IPA", "7B"),
        make_assignment(tas[2], Uuid::new_v4(), cls_7a, sem, "MTK", "7A"),
        make_assignment(tas[3], Uuid::new_v4(), cls_old, sem_old, "MTK", "9A"),
    ]);
    world
        .classrooms
        .insert(cls_7b, make_classroom(cls_7b, Some("7B"), Some("Kelas 7B")));
    world
        .classrooms
        .insert(cls_7a, make_classroom(cls_7a, Some("7A"), None));
    world.classroom_counts.insert((cls_7b, sem), 10);
    world.classroom_counts.insert((cls_7a, sem), 4);
    for &enr in &active_enrs {
        world
            .enrollments
            .push(make_enrollment(enr, Uuid::new_v4(), cls_7b, sem));
    }
    world
        .enrollments
        .push(make_enrollment(old_enr, Uuid::new_v4(), cls_old, sem_old));
    seed_institution_scores(&pool, tas, &active_enrs, old_enr).await?;
    seed_institution_attendance_and_cards(&pool, &active_enrs, old_enr).await?;

    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), &["dashboards.read"]);
    let ctx = setup_app_with_tz(pool, world, identity, jakarta_tz()).await?;
    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/institution",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let today_iso = format!("{}T00:00:00Z", today_jakarta(&jakarta_tz()));
    assert_eq!(
        body["data"],
        json!({
            "semester": { "id": sem, "name": "Ganjil", "academicYearName": "2026/2027" },
            "scoreCompleteness": [
                { "classroomId": cls_7a, "classroomName": "7A", "filled": 0, "expected": 4 },
                { "classroomId": cls_7b, "classroomName": "Kelas 7B", "filled": 6, "expected": 20 }
            ],
            "attendanceToday": {
                "present": 2,
                "sick": 1,
                "permit": 1,
                "absent": 1,
                "date": today_iso
            },
            "examScores": { "published": 2, "unpublished": 3 }
        })
    );
    assert_eq!(ctx.counters.ta_by_ids.load(Ordering::SeqCst), 1);
    let search_lim = ctx
        .counters
        .last_enrollment_search_limit
        .load(Ordering::SeqCst);
    assert!(search_lim > 0 && search_lim <= 2000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn institution_without_active_semester_still_counts_attendance_today(
    pool: PgPool,
) -> TestResult {
    let today = today_jakarta(&jakarta_tz());
    insert_attendance(&pool, Uuid::new_v4(), None, today, "PRESENT", false).await?;
    let identity = MockIdentityPort::new().with_user("admin", Uuid::new_v4(), &["dashboards.read"]);
    let ctx = setup_app_with_tz(pool, DashboardsWorld::default(), identity, jakarta_tz()).await?;
    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/dashboards/institution",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["semester"], Value::Null);
    assert_eq!(body["data"]["scoreCompleteness"], json!([]));
    assert_eq!(
        body["data"]["examScores"],
        json!({ "published": 0, "unpublished": 0 })
    );
    assert_eq!(body["data"]["attendanceToday"]["present"], json!(1));
    Ok(())
}
