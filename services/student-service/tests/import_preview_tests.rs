mod common;
mod placement_world;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use rust_xlsxwriter::Workbook;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

use placement_world::{TestResult, World};

fn import_file(rows: &[[&str; 13]]) -> TestResult<Vec<u8>> {
    let headers = [
        "NIS",
        "NISN",
        "Nama",
        "NIK",
        "Jenis Kelamin",
        "Tempat Lahir",
        "Tanggal Lahir",
        "Email",
        "Telepon",
        "Tingkat",
        "Kelas",
        "Username",
        "Password",
    ];
    let mut book = Workbook::new();
    let sheet = book.add_worksheet().set_name("Template Import Siswa")?;
    for (row, cells) in (0_u32..).zip(std::iter::once(&headers).chain(rows)) {
        for (column, cell) in (0_u16..).zip(cells) {
            sheet.write_string(row, column, *cell)?;
        }
    }
    let mut body =
        b"--edge\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.xlsx\"\r\n\r\n"
            .to_vec();
    body.extend(book.save_to_buffer()?);
    body.extend(b"\r\n--edge--\r\n");
    Ok(body)
}

async fn answer_account_lookups(world: &World) {
    Mock::given(method("POST"))
        .and(path("/accounts/lookups"))
        .respond_with(|request: &wiremock::Request| {
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or_default();
            let found: Vec<Value> = asked["accounts"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|account| {
                    let owner = (account["nik"] == "3204010101100002").then(Uuid::new_v4);
                    json!({ "usernameTaken": account["username"] == "sudah.ada", "nikOwnerId": owner })
                })
                .collect();
            ResponseTemplate::new(200).set_body_json(json!({ "data": found }))
        })
        .mount(&world.server)
        .await;
}

fn import_row<'a>(nis: &'a str, nik: &'a str, username: &'a str) -> [&'a str; 13] {
    [
        nis,
        nis,
        "Santri",
        nik,
        "L",
        "Bandung",
        "2010-05-17",
        "",
        "",
        "",
        "",
        username,
        "TrainRide1234!",
    ]
}

async fn preview_import(
    world: &World,
    rows: &[[&str; 13]],
) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let request = Request::post("/students/bulk-import")
        .header("authorization", "Bearer admin")
        .header("content-type", "multipart/form-data; boundary=edge")
        .body(Body::from(import_file(rows)?))?;
    let (status, mut body) = world.send(request).await?;
    assert_eq!(status, StatusCode::CREATED);
    match body["data"]["results"].take() {
        Value::Array(results) => Ok(results),
        _ => Err("no results".into()),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn import_preview_fails_rows_whose_username_or_nik_is_taken(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    answer_account_lookups(&world).await;
    let rows = [
        import_row("0002410001", "3204010101100001", "sudah.ada"),
        import_row("0002410002", "3204010101100002", "nik.ada"),
        import_row("0002410003", "3204010101100003", "masih.baru"),
        import_row("0002410004", "3204010101100004", "Masih.Baru"),
        import_row("0002410005", "3204010101100003", "nik.kembar"),
    ];
    let results = preview_import(&world, &rows).await?;
    let statuses: Vec<&Value> = results.iter().map(|row| &row["status"]).collect();
    assert_eq!(
        statuses,
        ["FAILED", "FAILED", "SUCCESS", "FAILED", "FAILED"]
    );
    for (row, value) in ["sudah.ada", "3204010101100002"].into_iter().enumerate() {
        let issue = &results[row]["issues"][0];
        assert_eq!(issue["code"], "REGISTERED_TO_OTHER_ACCOUNT");
        assert_eq!(issue["data"]["value"], value);
    }
    for (row, field) in [(3, "username"), (4, "nik")] {
        let issue = &results[row]["issues"][0];
        assert_eq!(issue["code"], "DUPLICATE_IN_FILE");
        assert_eq!(issue["data"]["field"], field);
        assert_eq!(issue["data"]["row"], 4);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn import_preview_asks_for_accounts_two_hundred_at_a_time(pool: PgPool) -> TestResult {
    let world = World::start(pool, true).await?;
    answer_account_lookups(&world).await;
    let codes: Vec<[String; 3]> = (0..401)
        .map(|n| {
            [
                format!("{:010}", 2_420_000 + n),
                format!("{}", 3_204_010_101_200_000_i64 + n),
                format!("murid.{n}"),
            ]
        })
        .collect();
    let rows: Vec<[&str; 13]> = codes
        .iter()
        .map(|[nis, nik, username]| import_row(nis, nik, username))
        .collect();
    let results = preview_import(&world, &rows).await?;
    assert!(results.iter().all(|row| row["status"] == "SUCCESS"));
    assert_eq!(world.identity_calls("POST", "/accounts/lookups").await, 3);
    Ok(())
}
