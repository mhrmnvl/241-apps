use std::sync::Arc;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::employee_directory::{EmployeeApp, person};
use crate::harness::{
    Editor, MESSAGE_EDITOR, STORY_EDITOR, TestResult, WORK_EDITOR, build_app_with, send,
};

fn requests(list: &str, id: &str) -> [(Method, String, &'static str); 9] {
    let one = format!("{list}/{id}");
    [
        (Method::GET, list.to_owned(), "read"),
        (Method::GET, one.clone(), "read"),
        (Method::POST, list.to_owned(), "create"),
        (Method::PATCH, one.clone(), "update"),
        (Method::DELETE, one.clone(), "delete"),
        (Method::POST, format!("{one}/restore"), "delete"),
        (Method::POST, format!("{one}/publish"), "publish"),
        (Method::POST, format!("{one}/unpublish"), "publish"),
        (Method::POST, format!("{one}/archive"), "publish"),
    ]
}

fn body(method: &Method, kind: &str) -> Option<Value> {
    (*method != Method::GET && *method != Method::DELETE).then(|| {
        json!({
            "version": 0, "kind": kind, "title": "a", "body": "a", "name": "a", "detail": "a",
            "studentName": "a", "className": "a", "message": "a", "employeeId": Uuid::from_u128(1)
        })
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn each_menu_asks_for_its_own_five_permissions(pool: PgPool) -> TestResult {
    let employees = EmployeeApp::start(&[person(1, "Aisyah", &[])]).await;
    let app = build_app_with(pool, Arc::new(employees.directory(Duration::ZERO)?))?;
    let story = Editor {
        app: &app,
        list: "/portal/stories",
        permissions: STORY_EDITOR,
    }
    .add(json!({ "kind": "PARENT", "body": "Baik.", "name": "Dewi", "detail": "Orang tua" }))
    .await?;
    let work = Editor {
        app: &app,
        list: "/portal/works",
        permissions: WORK_EDITOR,
    }
    .add(json!({ "kind": "POEM", "title": "Pagi", "body": "Pagi", "studentName": "Rafi", "className": "VII" }))
    .await?;
    let message = Editor {
        app: &app,
        list: "/portal/employee-messages",
        permissions: MESSAGE_EDITOR,
    }
    .add(json!({ "employeeId": Uuid::from_u128(1), "message": "Halo" }))
    .await?;

    for (module, list, id, kind, other) in [
        (
            "portal-stories",
            "/portal/stories",
            &story,
            "STUDENT",
            WORK_EDITOR,
        ),
        (
            "portal-works",
            "/portal/works",
            &work,
            "POEM",
            MESSAGE_EDITOR,
        ),
        (
            "portal-employee-messages",
            "/portal/employee-messages",
            &message,
            "-",
            STORY_EDITOR,
        ),
    ] {
        for (method, uri, action) in requests(list, id) {
            let (status, _) = send(&app, method.clone(), &uri, None, body(&method, kind)).await?;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
            let all_but_one = ["read", "create", "update", "delete", "publish"]
                .into_iter()
                .filter(|other| *other != action)
                .map(|other| format!("{module}.{other}"))
                .collect::<Vec<_>>()
                .join(",");
            for permissions in [other, &all_but_one] {
                let (status, _) = send(
                    &app,
                    method.clone(),
                    &uri,
                    Some(permissions),
                    body(&method, kind),
                )
                .await?;
                assert_eq!(
                    status,
                    StatusCode::FORBIDDEN,
                    "{method} {uri} {permissions}"
                );
            }
        }
        let (status, kept) = send(
            &app,
            Method::GET,
            &format!("{list}/{id}"),
            Some(&format!("{module}.read")),
            None,
        )
        .await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(kept["data"]["version"], 0);
        assert!(kept["data"].get("createdById").is_none());
    }
    Ok(())
}
