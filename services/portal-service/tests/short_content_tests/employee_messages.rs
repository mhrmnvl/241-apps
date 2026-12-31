use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::{Method, StatusCode};
use jiff::{SignedDuration, Timestamp};
use portal_service::modules::employee_messages;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::employee_directory::{EmployeeApp, Person, person};
use crate::harness::{Editor, MESSAGE_EDITOR, TestResult, build_app, build_app_with, see, send};

const LIST: &str = "/portal/employee-messages";
const PUBLIC: &str = "/portal/public/employee-messages";

fn staff() -> Vec<Person> {
    vec![
        person(1, "Zahra", &[("Kepala Madrasah", "LEADERSHIP")]),
        person(2, "Budi", &[("Guru", "EDUCATOR")]),
        person(3, "Cici", &[("Kepala TU", "EDUCATION_STAFF")]),
        person(4, "Aisyah", &[("Guru", "EDUCATOR")]),
        person(5, "Dedi", &[("Tamu", "GUEST")]),
    ]
}

fn message(number: u128, text: &str) -> Value {
    json!({ "employeeId": Uuid::from_u128(number), "message": text })
}

const fn editor(app: &Router) -> Editor<'_> {
    Editor {
        app,
        list: LIST,
        permissions: MESSAGE_EDITOR,
    }
}

async fn open(
    pool: PgPool,
    people: &[Person],
) -> Result<(EmployeeApp, Router), Box<dyn std::error::Error>> {
    let employees = EmployeeApp::start(people).await;
    let directory = Arc::new(employees.directory(Duration::ZERO)?);
    let app = build_app_with(pool, directory)?;
    Ok((employees, app))
}

#[sqlx::test(migrations = "./migrations")]
async fn visitors_see_published_messages_of_present_employees_only(pool: PgPool) -> TestResult {
    let (employees, app) = open(pool.clone(), &staff()).await?;
    let editor = editor(&app);
    assert_eq!(see(&app, PUBLIC).await?["data"], json!([]));
    let mut ids = Vec::new();
    for (number, text) in [(5, "Lima"), (3, "Tiga"), (2, "Dua"), (1, "Satu")] {
        ids.push(editor.publish_new(message(number, text)).await?);
    }
    editor.add(message(4, "Rahasia")).await?;

    let answer = see(&app, PUBLIC).await?;
    assert_eq!(
        answer["data"],
        json!([
            { "id": ids[3], "name": "Zahra", "position": "Kepala Madrasah", "group": "LEADERSHIP", "message": "Satu" },
            { "id": ids[2], "name": "Budi", "position": "Guru", "group": "EDUCATOR", "message": "Dua" },
            { "id": ids[1], "name": "Cici", "position": "Kepala TU", "group": "EDUCATION_STAFF", "message": "Tiga" },
            { "id": ids[0], "name": "Dedi", "position": "Tamu", "group": null, "message": "Lima" },
        ])
    );
    let text = answer.to_string();
    assert!(!text.contains("Aisyah") && !text.contains("Rahasia") && !text.contains("NIP"));
    for person in staff() {
        assert!(!text.contains(&person.id.to_string()));
        assert!(!text.contains(&person.user_id.to_string()));
    }

    employees.answer(&staff()[1..]).await;
    let names = see(&app, PUBLIC).await?["data"].clone();
    assert_eq!(names.as_array().map(Vec::len), Some(3));
    assert!(!names.to_string().contains("Zahra"));
    let (_, kept) = editor
        .send(Method::GET, &format!("/{}", ids[3]), None)
        .await?;
    assert_eq!(kept["data"]["message"], "Satu");
    assert_eq!(kept["data"]["employeeName"], Value::Null);

    employees.fail().await;
    assert_eq!(see(&app, PUBLIC).await?["data"], names);
    let without_employees = build_app(pool)?;
    assert_eq!(see(&without_employees, PUBLIC).await?["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_message_leaves_the_site_with_its_status(pool: PgPool) -> TestResult {
    let (_employees, app) = open(pool.clone(), &staff()).await?;
    let editor = editor(&app);
    let shown = async || {
        let answer = see(&app, PUBLIC).await?;
        Ok::<_, Box<dyn std::error::Error>>(answer["data"].as_array().map_or(0, Vec::len))
    };
    let id = editor.publish_new(message(1, "Satu")).await?;
    for (step, version, expected) in [
        ("unpublish", 1, 0),
        ("publish", 2, 1),
        ("archive", 3, 0),
        ("publish", 4, 1),
    ] {
        assert_eq!(editor.step(&id, step, version).await?.0, StatusCode::OK);
        assert_eq!(shown().await?, expected, "{step}");
    }
    editor.send(Method::DELETE, &format!("/{id}"), None).await?;
    assert_eq!(shown().await?, 0);

    let id = editor.add(message(2, "Dua")).await?;
    let later = Timestamp::now() + SignedDuration::from_hours(1);
    let body = json!({ "version": 0, "scheduledAt": later });
    editor
        .send(Method::POST, &format!("/{id}/publish"), Some(body))
        .await?;
    assert_eq!(shown().await?, 0);
    assert_eq!(
        employee_messages::normalize_due_scheduled(&pool, Timestamp::now()).await?,
        0
    );
    let after = later + SignedDuration::from_secs(1);
    assert_eq!(
        employee_messages::normalize_due_scheduled(&pool, after).await?,
        1
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn each_employee_has_one_message(pool: PgPool) -> TestResult {
    let (_employees, app) = open(pool, &staff()).await?;
    let editor = editor(&app);
    let (first, second) = tokio::join!(
        editor.create(message(1, "Satu")),
        editor.create(message(1, "Dua"))
    );
    let (first, second) = (first?, second?);
    let (kept, refused) = if first.0 == StatusCode::CREATED {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(kept.0, StatusCode::CREATED);
    assert_eq!(refused.0, StatusCode::CONFLICT);
    assert_eq!(refused.1["code"], "EMPLOYEE_MESSAGE_EXISTS");

    let id = kept.1["data"]["id"].as_str().ok_or("no id")?;
    editor.send(Method::DELETE, &format!("/{id}"), None).await?;
    editor.add(message(1, "Baru")).await?;
    let (status, refusal) = editor
        .send(Method::POST, &format!("/{id}/restore"), None)
        .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refusal["code"], "EMPLOYEE_MESSAGE_EXISTS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_messages_are_refused(pool: PgPool) -> TestResult {
    let (_employees, app) = open(pool.clone(), &staff()).await?;
    let editor = editor(&app);
    for (body, status, code) in [
        (message(1, "  "), 400, "FIELD_LENGTH_OUT_OF_RANGE"),
        (
            message(1, &"a".repeat(201)),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (message(99, "Halo"), 404, "EMPLOYEE_NOT_FOUND"),
    ] {
        let answer = editor.create(body).await?;
        assert_eq!(answer.0.as_u16(), status);
        assert_eq!(answer.1["code"], code);
    }
    let id = editor.add(message(1, &"é".repeat(200))).await?;
    let change = |version: i32| json!({ "version": version, "message": " Satu\n kata " });
    let path = format!("/{id}");
    let (first, second) = tokio::join!(
        editor.send(Method::PATCH, &path, Some(change(0))),
        editor.send(Method::PATCH, &path, Some(change(0)))
    );
    let mut statuses = [first?.0.as_u16(), second?.0.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
    let (_, kept) = editor.send(Method::GET, &path, None).await?;
    assert_eq!(kept["data"]["message"], "Satu kata");

    let without_employees = build_app(pool)?;
    let offline = Editor {
        app: &without_employees,
        ..editor
    };
    let (status, refusal) = offline.create(message(2, "Halo")).await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refusal["code"], "EMPLOYEE_DIRECTORY_UNAVAILABLE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_picker_gives_names_and_positions_to_editors_only(pool: PgPool) -> TestResult {
    let (_employees, app) = open(pool, &staff()).await?;
    let picker = format!("{LIST}/employees");
    let (status, _) = send(&app, Method::GET, &picker, None, None).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for other in ["portal-stories.read", "portal-employee-messages.publish"] {
        let (status, _) = send(&app, Method::GET, &picker, Some(other), None).await?;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let editor = editor(&app);
    let (status, answer) = editor.send(Method::GET, "/employees", None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        answer["data"][0],
        json!({ "id": Uuid::from_u128(4), "name": "Aisyah", "position": "Guru" })
    );
    assert_eq!(answer["data"].as_array().map(Vec::len), Some(5));
    let text = answer.to_string();
    assert!(!text.contains("NIP") && !text.contains(&Uuid::from_u128(1001).to_string()));

    editor.add(message(2, "Dua")).await?;
    editor.publish_new(message(3, "Tiga")).await?;
    let (_, list) = editor.send(Method::GET, "?status=DRAFT", None).await?;
    assert_eq!(list["meta"]["total"], 1);
    assert_eq!(list["data"][0]["employeeName"], "Budi");
    assert_eq!(list["data"][0]["employeePosition"], "Guru");
    Ok(())
}
