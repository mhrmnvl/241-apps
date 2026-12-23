mod common;
#[path = "homeroom_http_tests/helpers.rs"]
mod helpers;

use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    HomeroomWorld, get, make_classroom, make_enrollment, make_profile, register_semester, setup_app,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::path;
use wiremock::{Mock, ResponseTemplate};

#[sqlx::test(migrations = "./migrations")]
async fn a_homeroom_teacher_reaches_the_parents_of_the_own_class_only(pool: PgPool) -> TestResult {
    let (semester, room, other_room) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (teacher, employee) = (Uuid::new_v4(), Uuid::new_v4());
    let mut world = HomeroomWorld::default();
    register_semester(&mut world, semester, Uuid::new_v4(), "Ganjil", true);
    for (id, code) in [(room, "VII-A"), (other_room, "VII-B")] {
        let (summary, supervised) = make_classroom(id, code, code, Uuid::new_v4());
        world.classrooms.insert(id, summary);
        if id == room {
            world
                .supervised_by_employee
                .insert((employee, semester), vec![supervised]);
        }
    }
    world.employee_by_user.insert(teacher, employee);
    let mut students = Vec::new();
    for (name, nis) in [("Ali", "101"), ("Budi", "102")] {
        let (enrollment, user) = (Uuid::new_v4(), Uuid::new_v4());
        let row = make_enrollment(enrollment, room, semester, user, name, nis);
        students.push(row.student_id);
        world.enrollments.insert(enrollment, row);
        world
            .profiles
            .insert(user, make_profile(user, name, "MALE", "Garut"));
    }
    let identity =
        MockIdentityPort::new().with_user("homeroom", teacher, &["homeroom-records.read"]);
    let ctx = setup_app(pool, world, identity).await?;
    let contact = json!({ "relation": "FATHER", "name": "Mahmud", "phone": "081234567890" });
    Mock::given(path("/students/personal-data/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [
            {
                "id": students[0], "userId": Uuid::new_v4(),
                "father": { "name": "Mahmud", "occupation": null },
                "parentContacts": [contact]
            },
            { "id": students[1], "userId": Uuid::new_v4(), "parentContacts": [] }
        ] })))
        .with_priority(1)
        .mount(&ctx.server)
        .await;

    let own = format!("/homeroom/classrooms/{room}/data");
    let (status, body) = get(&ctx.app, &own, Some("homeroom")).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["students"][0]["studentName"], "Ali");
    assert_eq!(
        body["data"]["students"][0]["parentContacts"],
        json!([contact])
    );
    assert_eq!(body["data"]["students"][1]["parentContacts"], json!([]));

    let other = format!("/homeroom/classrooms/{other_room}/data");
    let (status, _) = get(&ctx.app, &other, Some("homeroom")).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    Ok(())
}
