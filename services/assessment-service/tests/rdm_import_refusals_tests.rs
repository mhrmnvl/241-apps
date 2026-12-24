mod common;
mod rdm_http_tests {
    pub(crate) mod helpers;
}

use axum::http::StatusCode;
use common::TestResult;
use rdm_http_tests::helpers::{
    RdmTestEnv, TEACHER_TOKEN, XLSX_MIME, build_styled_template, make_enrollment,
    replace_zip_entry, seed_item, seed_score, send_multipart, setup_rdm_env,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn upload(
    env: &RdmTestEnv,
    uri: &str,
    file: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let assignment = env.ta_id.to_string();
    send_multipart(
        &env.app,
        uri,
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &assignment)],
        Some(("file", "import.xlsx", XLSX_MIME, file)),
    )
    .await
}

fn workbook(scores: [u32; 3]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let students = [("1", "", "Ahmad"), ("2", "", "Budi"), ("3", "", "Citra")];
    let template = build_styled_template("sumatif", "IX.A/Informatika", &students)?;
    let text = |cell: &str, value: &str| {
        format!("<c r=\"{cell}\" t=\"inlineStr\"><is><t>{value}</t></is></c>")
    };
    let rows = scores
        .iter()
        .enumerate()
        .map(|(index, score)| {
            let row = index + 7;
            let nis = text(&format!("C{row}"), &(index + 1).to_string());
            format!("<row r=\"{row}\">{nis}<c r=\"F{row}\"><v>{score}</v></c></row>")
        })
        .collect::<Vec<_>>()
        .concat();
    let sheet = format!(
        "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData><row r=\"2\">{}{}</row>{rows}</sheetData></worksheet>",
        text("B2", "UH 1"),
        text("E2", "IX.A/Informatika"),
    );
    replace_zip_entry(&template, "xl/worksheets/sheet1.xml", sheet.as_bytes())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_preview_names_the_rows_that_the_import_refuses(pool: PgPool) -> TestResult {
    let (classroom, semester) = (Uuid::new_v4(), Uuid::new_v4());
    let students = [("1", "Ahmad"), ("2", "Budi"), ("3", "Citra")]
        .map(|(nis, name)| make_enrollment(classroom, semester, Some(nis), None, name, "ACTIVE"));
    let env = setup_rdm_env(pool.clone(), "IX.A", "Informatika", &students).await?;
    let item = seed_item(&pool, env.ta_id, "UH 1", "DAILY", 100.0, None, None).await?;
    for student in &students {
        seed_score(&pool, student.id, item, Some(70.0), None).await?;
    }
    for (student, change) in [
        (
            &students[0],
            "corrected_by_id = gen_random_uuid(), corrected_at = now()",
        ),
        (&students[1], "deleted_at = now()"),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE student_scores SET {change} WHERE enrollment_id = $1"
        )))
        .bind(student.id)
        .execute(&pool)
        .await?;
    }

    let refused = workbook([80, 80, 80])?;
    let (status, preview) = upload(&env, "/assessment-items/rdm/import/preview", &refused).await?;
    assert_eq!(status, StatusCode::OK);
    let named: Vec<_> = preview["data"]["refusedRows"]
        .as_array()
        .ok_or("no refused rows")?
        .iter()
        .map(|row| (row["row"].clone(), row["refusal"]["code"].clone()))
        .collect();
    assert_eq!(
        named,
        [
            (json!(7), json!("SCORE_PROTECTED")),
            (json!(8), json!("SCORE_DELETED")),
        ]
    );
    assert_eq!(
        preview["data"]["refusedRows"][0]["sheetName"],
        preview["data"]["sheets"][0]["sheetName"]
    );
    let (status, _) = upload(&env, "/assessment-items/rdm/import", &refused).await?;
    assert_eq!(status, StatusCode::CONFLICT);

    let unchanged: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM student_scores WHERE score = 70")
        .fetch_one(&pool)
        .await?;
    assert_eq!(unchanged, 3);
    Ok(())
}
