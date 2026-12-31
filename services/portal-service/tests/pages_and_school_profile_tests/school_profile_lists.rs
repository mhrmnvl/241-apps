use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, StatusCode};
use portal_service::shared::upload::inline_media_response;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::profile_revisions::profile_uri;
use super::{TestResult, assert_media_reachable, build_harness, insert_test_file, send_json};

pub(super) type Answer = Result<(StatusCode, Value), Box<dyn std::error::Error>>;

pub(super) fn valid_editorial_payload(
    slide_file_id: Option<Uuid>,
    principal_file_id: Option<Uuid>,
) -> Value {
    json!({
        "hero": {
            "headline": "Madrasah Unggul Berkarakter",
            "description": "Membentuk generasi berakhlak karimah dan berprestasi.",
            "primaryCtaLabel": "Daftar Sekarang",
            "primaryCtaUrl": "/pendaftaran",
            "slides": [
                {
                    "fileId": slide_file_id,
                    "builtInSrc": "/hero/baiat.webp",
                    "title": "Upacara Bai'at",
                    "caption": "Pembinaan karakter siswa",
                    "alt": "Siswa mengikuti upacara bai'at"
                }
            ]
        },
        "about": {
            "principalGreetingTitle": "Sambutan Mudir",
            "principalGreetingBody": "  Assalamu'alaikum  ",
            "principalPhotoFileId": principal_file_id,
            "history": "   ",
            "vision": "Mencetak generasi Qur'ani",
            "missions": ["Menghafal Al-Qur'an", "Menguasai Sains"],
            "serviceHours": "Senin - Sabtu 07.00 - 15.00",
            "accreditation": {
                "grade": "A",
                "certificateNumber": "   ",
                "year": 2025
            }
        },
        "highlights": [
            {
                "title": "Tahfidz",
                "description": "Program tahfidz intensif"
            }
        ],
        "gravityPills": ["Tahfidz", "Sains"]
    })
}

fn role(id: &str, level: i64) -> Value {
    json!({ "id": id, "name": format!("Role {id}"), "duty": "Duty", "level": level })
}

fn whole_structure() -> Value {
    json!({
        "roles": [role("head", 1), role("deputy", 2), role("homeroom", 3)],
        "needs": [{ "label": "Report card", "roleId": "homeroom" }]
    })
}

fn download(file_id: Uuid) -> Value {
    json!({ "title": "School rules", "description": "Daily rules.", "fileId": file_id })
}

fn payload_with(structure: Value, downloads: Value) -> Value {
    let mut payload = valid_editorial_payload(None, None);
    payload["structure"] = structure;
    payload["downloads"] = downloads;
    payload
}

pub(super) async fn save(app: &Router, payload: Value) -> Answer {
    let uri = profile_uri(app, "draft").await?;
    let (status, _, body) =
        send_json(app, Method::PUT, &uri, Some("tok-portal"), Some(payload)).await?;
    Ok((status, body))
}

pub(super) async fn publish(app: &Router) -> Answer {
    let uri = profile_uri(app, "publish").await?;
    let (status, _, body) = send_json(app, Method::POST, &uri, Some("tok-portal"), None).await?;
    Ok((status, body))
}

pub(super) async fn public_editorial(app: &Router) -> Result<Value, Box<dyn std::error::Error>> {
    let uri = "/portal/public/school-profile";
    let (status, _, mut body) = send_json(app, Method::GET, uri, None, None).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(body["data"]["editorial"].take())
}

async fn delete_status(
    app: &Router,
    file_id: Uuid,
) -> Result<StatusCode, Box<dyn std::error::Error>> {
    let uri = format!("/files/{file_id}");
    let (status, _, _) = send_json(app, Method::DELETE, &uri, Some("tok-portal"), None).await?;
    Ok(status)
}

pub(super) async fn store_published(pool: &PgPool, published: Value) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO portal_school_profiles (key, published, published_at)
         VALUES ('default', $1, now())
         ON CONFLICT (key) DO UPDATE SET published = EXCLUDED.published",
    )
    .bind(published)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn defaults_and_older_profiles_have_empty_lists(pool: PgPool) -> TestResult {
    let empty = json!({ "roles": [], "needs": [] });
    let h = build_harness(pool.clone())?;
    let defaults = public_editorial(&h.app).await?;
    assert_eq!(defaults["structure"], empty);
    assert_eq!(defaults["downloads"], json!([]));

    store_published(&pool, valid_editorial_payload(None, None)).await?;
    let h = build_harness(pool)?;
    let older = public_editorial(&h.app).await?;
    assert_eq!(older["hero"]["headline"], "Madrasah Unggul Berkarakter");
    assert_eq!(older["structure"], empty);
    assert_eq!(older["downloads"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn structure_is_empty_or_whole(pool: PgPool) -> TestResult {
    let h = build_harness(pool)?;
    let level = |level: i64, count: usize| -> Vec<Value> {
        (0..count)
            .map(|i| role(&format!("l{level}-{i}"), level))
            .collect()
    };
    let with_head = |others: Vec<Value>| [vec![role("head", 1)], others].concat();
    let need = |role_id: &str| json!({ "label": "Report card", "roleId": role_id });
    let cases = [
        (level(2, 1), vec![], "ONE_TOP_ROLE_REQUIRED"),
        (level(1, 2), vec![], "ONE_TOP_ROLE_REQUIRED"),
        (with_head(level(2, 5)), vec![], "TOO_MANY_ROLES_ON_LEVEL"),
        (with_head(level(3, 5)), vec![], "TOO_MANY_ROLES_ON_LEVEL"),
        (with_head(level(2, 12)), vec![], "TOO_MANY_ROLES"),
        (
            with_head(vec![role("head", 2)]),
            vec![],
            "DUPLICATE_ROLE_IDS",
        ),
        (with_head(level(4, 1)), vec![], "FIELD_OUT_OF_RANGE"),
        (with_head(level(0, 1)), vec![], "FIELD_OUT_OF_RANGE"),
        (with_head(vec![]), vec![need("gone")], "NEED_ROLE_NOT_FOUND"),
        (vec![], vec![need("head")], "NEED_ROLE_NOT_FOUND"),
        (with_head(vec![]), vec![need("head"); 13], "TOO_MANY_NEEDS"),
    ];
    for (roles, needs, code) in cases {
        let structure = json!({ "roles": roles, "needs": needs });
        let (status, body) = save(&h.app, payload_with(structure.clone(), json!([]))).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{structure}");
        assert_eq!(body["code"], code, "{structure}");
    }

    let full = with_head([level(2, 4), level(3, 4)].concat());
    let structure = json!({ "roles": full, "needs": vec![need(" head "); 12] });
    let (status, body) = save(&h.app, payload_with(structure, json!([]))).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let saved = &body["data"]["draft"]["structure"];
    assert_eq!(saved["roles"].as_array().map(Vec::len), Some(9));
    assert_eq!(saved["needs"][0]["roleId"], "head");

    let empty = json!({ "roles": [], "needs": [] });
    let (status, _) = save(&h.app, payload_with(empty, json!([]))).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn texts_of_the_lists_have_limits(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone())?;
    let pdf = insert_test_file(&pool, "application/pdf", "pdf").await?;
    let whole = || payload_with(whole_structure(), json!([download(pdf)]));
    for (pointer, max, field) in [
        ("/structure/roles/0/name", 80, "roleName"),
        ("/structure/roles/0/duty", 300, "roleDuty"),
        ("/structure/needs/0/label", 60, "needLabel"),
        ("/downloads/0/title", 100, "downloadTitle"),
        ("/downloads/0/description", 200, "downloadDescription"),
    ] {
        let mut at_limit = whole();
        *at_limit.pointer_mut(pointer).ok_or("missing field")? = json!("x".repeat(max));
        assert_eq!(save(&h.app, at_limit).await?.0, StatusCode::OK, "{pointer}");

        let mut too_long = whole();
        *too_long.pointer_mut(pointer).ok_or("missing field")? = json!("x".repeat(max + 1));
        let (status, body) = save(&h.app, too_long).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{pointer}");
        assert_eq!(body["code"], "FIELD_LENGTH_OUT_OF_RANGE");
        assert_eq!(body["data"]["field"], field);

        let mut blank = whole();
        *blank.pointer_mut(pointer).ok_or("missing field")? = json!("  ");
        let optional = field == "downloadDescription";
        assert_eq!(
            save(&h.app, blank).await?.0 == StatusCode::OK,
            optional,
            "{pointer}"
        );
    }
    let many = payload_with(whole_structure(), json!(vec![download(pdf); 13]));
    let (status, body) = save(&h.app, many).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "TOO_MANY_DOWNLOADS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn downloads_are_pdf_and_pictures_are_images(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone())?;
    let pdf = insert_test_file(&pool, "application/pdf", "pdf").await?;
    let image = insert_test_file(&pool, "image/png", "png").await?;

    let as_download = |id| payload_with(json!({}), json!([download(id)]));
    let (status, body) = save(&h.app, as_download(image)).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "INVALID_FILE_TYPE");
    assert_eq!(body["data"]["allowed"], json!(["PDF"]));
    let (status, body) = save(&h.app, as_download(Uuid::new_v4())).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "FILE_NOT_FOUND");

    let mut both = valid_editorial_payload(Some(pdf), None);
    both["downloads"] = json!([download(pdf)]);
    let (status, body) = save(&h.app, both).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "INVALID_FILE_TYPE");

    let mut right = valid_editorial_payload(Some(image), None);
    right["downloads"] = json!([download(pdf)]);
    assert_eq!(save(&h.app, right).await?.0, StatusCode::OK);

    sqlx::query("UPDATE files SET mime_type = 'image/png' WHERE id = $1")
        .bind(pdf)
        .execute(&pool)
        .await?;
    let (status, body) = publish(&h.app).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "INVALID_FILE_TYPE");
    sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
        .bind(pdf)
        .execute(&pool)
        .await?;
    let (status, body) = publish(&h.app).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "FILE_NOT_FOUND");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn lists_and_files_are_public_only_while_published(pool: PgPool) -> TestResult {
    let h = build_harness(pool.clone())?;
    let pdf = insert_test_file(&pool, "application/pdf", "pdf").await?;
    let filled = payload_with(whole_structure(), json!([download(pdf)]));

    assert_eq!(save(&h.app, filled).await?.0, StatusCode::OK);
    let hidden = public_editorial(&h.app).await?;
    assert_eq!(hidden["structure"]["roles"], json!([]));
    assert_eq!(hidden["downloads"], json!([]));
    assert_media_reachable(&h.app, pdf, false).await?;
    assert_eq!(delete_status(&h.app, pdf).await?, StatusCode::CONFLICT);

    assert_eq!(publish(&h.app).await?.0, StatusCode::OK);
    let shown = public_editorial(&h.app).await?;
    assert_eq!(shown["structure"], whole_structure());
    assert_eq!(shown["downloads"], json!([download(pdf)]));
    assert_media_reachable(&h.app, pdf, true).await?;
    assert_eq!(delete_status(&h.app, pdf).await?, StatusCode::CONFLICT);

    let emptied = payload_with(json!({}), json!([]));
    assert_eq!(save(&h.app, emptied).await?.0, StatusCode::OK);
    assert_media_reachable(&h.app, pdf, true).await?;
    assert_eq!(delete_status(&h.app, pdf).await?, StatusCode::CONFLICT);
    assert_eq!(publish(&h.app).await?.0, StatusCode::OK);
    assert_media_reachable(&h.app, pdf, false).await?;
    assert_eq!(delete_status(&h.app, pdf).await?, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn broken_list_becomes_empty_and_the_rest_stays(pool: PgPool) -> TestResult {
    let file_id = Uuid::new_v4();
    let good = payload_with(whole_structure(), json!([download(file_id)]));
    let mut no_head = good.clone();
    no_head["structure"]["roles"][0]["level"] = json!(2);
    let mut wrong_shape = good.clone();
    wrong_shape["structure"] = json!("text");
    let mut no_title = good.clone();
    no_title["downloads"][0]["title"] = json!("");
    let mut bad_hero = good.clone();
    bad_hero["hero"]["headline"] = json!("");

    let kept_headline = "Madrasah Unggul Berkarakter";
    for (stored, roles, downloads, keeps_hero) in [
        (good, 3, 1, true),
        (no_head, 0, 1, true),
        (wrong_shape, 0, 1, true),
        (no_title, 3, 0, true),
        (bad_hero, 3, 1, false),
    ] {
        store_published(&pool, stored).await?;
        let h = build_harness(pool.clone())?;
        let read = public_editorial(&h.app).await?;
        let count = |list: &Value| list.as_array().map(Vec::len);
        assert_eq!(read["hero"]["headline"] == kept_headline, keeps_hero);
        assert_eq!(read["about"]["vision"].is_string(), keeps_hero);
        assert_eq!(count(&read["structure"]["roles"]), Some(roles));
        assert_eq!(count(&read["downloads"]), Some(downloads));
    }
    Ok(())
}

#[test]
fn preview_streams_a_download_as_pdf() {
    let answer = inline_media_response(b"%PDF-1.7".to_vec(), "application/pdf");
    assert_eq!(answer.headers()[CONTENT_TYPE], "application/pdf");
}
