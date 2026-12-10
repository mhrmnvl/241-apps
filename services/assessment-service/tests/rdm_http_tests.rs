mod common;
mod rdm_http_tests {
    pub mod helpers;
}

use std::io::Cursor;

use assessment_service::modules::rdm::domain::{
    RdmKind, RosterStudent, StudentMatchRow, build_filled_file_name, detect_rdm_kind,
    from_rdm_value, has_xlsx_extension, is_rdm_no_op, match_students, normalize_student_id_f64,
    same_name, to_rdm_value,
};
use axum::http::{Method, StatusCode};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use calamine::{Data, DataType, Reader, Xlsx};
use common::{TestResult, send_json};
use rdm_http_tests::helpers::{
    NO_EMP_TOKEN, OTHER_TOKEN, SETTINGS_TOKEN, TEACHER_TOKEN, XLSX_MIME, build_styled_template,
    extract_cell_style_attr, make_enrollment, read_zip_entry_string, replace_zip_entry, seed_item,
    seed_score, send_multipart, send_multipart_chunked, send_raw, setup_rdm_env,
    upsert_zip_entries,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[test]
fn domain_to_rdm_value_rounds_half_up_and_clamps() {
    assert_eq!(to_rdm_value(17.5, 20.0), 88);
    assert_eq!(to_rdm_value(84.5, 100.0), 85);
    assert_eq!(to_rdm_value(0.575, 1.0), 58);
    assert_eq!(to_rdm_value(120.0, 100.0), 100);
    assert_eq!(to_rdm_value(-5.0, 100.0), 0);
    assert_eq!(to_rdm_value(15.0, 0.0), 0);
    assert_eq!(to_rdm_value(f64::NAN, 100.0), 0);
}

#[test]
fn domain_from_rdm_value_no_op_and_normalize() {
    assert!((from_rdm_value(88, 20.0) - 17.6).abs() < 1e-6);
    assert!((from_rdm_value(14, 100.0) - 14.0).abs() < 1e-6);
    assert!((from_rdm_value(0, 20.0) - 0.0).abs() < 1e-6);
    assert!(is_rdm_no_op(Some(17.5), 88, 20.0));
    assert!(!is_rdm_no_op(None, 88, 20.0));
    assert!(!is_rdm_no_op(Some(17.4), 88, 20.0));
    assert!(same_name("  UH 1 ", "uh 1"));
    assert_eq!(normalize_student_id_f64(260_002.0), "260002");
    assert_eq!(normalize_student_id_f64(1e21), "1000000000000000000000");
}

#[test]
fn domain_detect_rdm_kind_valid_and_invalid() -> TestResult {
    assert_eq!(detect_rdm_kind(&["SAS 1".to_owned()])?, RdmKind::Sas);
    assert_eq!(
        detect_rdm_kind(&["SUM 1".to_owned(), "SUM 2".to_owned()])?,
        RdmKind::Sumatif
    );
    let fifteen: Vec<String> = (1..=15).map(|i| format!("SUM {i}")).collect();
    assert_eq!(detect_rdm_kind(&fifteen)?, RdmKind::Sumatif);

    for bad in [
        vec![],
        vec!["Sheet1".to_owned()],
        vec!["SUM 0".to_owned()],
        vec!["SUM 01".to_owned()],
        vec!["SUM 16".to_owned()],
        vec!["SUM 1".to_owned(), "SUM 1".to_owned()],
        vec!["SAS 1".to_owned(), "SUM 1".to_owned()],
    ] {
        assert!(detect_rdm_kind(&bad).is_err());
    }
    Ok(())
}

fn roster_entry(id: Uuid, nis: Option<&str>, nisn: Option<&str>, name: &str) -> RosterStudent {
    RosterStudent {
        enrollment_id: id,
        nis: nis.map(str::to_owned),
        nisn: nisn.map(str::to_owned),
        name: name.to_owned(),
    }
}

fn match_row(row: u32, nis: &str, nisn: &str) -> StudentMatchRow {
    StudentMatchRow {
        row,
        nis: nis.to_owned(),
        nisn: nisn.to_owned(),
    }
}

#[test]
fn domain_match_students_handles_nis_nisn_ambiguity_and_missing() {
    let (e1, e2, e3, e4) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let roster = vec![
        roster_entry(e1, Some("260001"), Some("0143909888"), "Aisyah"),
        roster_entry(e2, Some("260002"), Some("0143909889"), "Budi"),
        roster_entry(e3, None, Some("0143909890"), "Citra"),
        roster_entry(e4, None, None, "Dedi"),
    ];
    let rows = vec![
        match_row(7, "260001", ""),
        match_row(8, "", "0143909888"),
        match_row(9, "260002", "0143909889"),
        match_row(10, "999999", ""),
    ];
    let res = match_students(&rows, &roster);
    assert_eq!(res.matched.get(&9), Some(&e2));
    assert_eq!(res.matched.len(), 1);
    assert_eq!(res.ambiguous_rows, vec![7, 8]);
    assert_eq!(res.unmatched_rows, vec![10]);
    let missing_ids: Vec<Uuid> = res.missing.iter().map(|s| s.enrollment_id).collect();
    assert_eq!(missing_ids, vec![e1, e3, e4]);
}

#[sqlx::test(migrations = "./migrations")]
async fn settings_get_and_put_validates_sumatif_and_sas_types(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool, "IX.A", "Informatika", &[]).await?;

    let (status, body) = send_json(
        &env.app,
        Method::GET,
        "/assessment-settings/rdm",
        Some(SETTINGS_TOKEN),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["sasType"], "FINAL");
    assert_eq!(
        body["data"]["sumatifTypes"],
        json!(["DAILY", "ASSIGNMENT", "PRACTICAL", "MIDTERM"])
    );

    let (empty_status, _) = send_json(
        &env.app,
        Method::PUT,
        "/assessment-settings/rdm",
        Some(SETTINGS_TOKEN),
        None,
        Some(json!({ "sumatifTypes": [], "sasType": "FINAL" })),
    )
    .await?;
    assert_eq!(empty_status, StatusCode::BAD_REQUEST);

    let (overlap_status, _) = send_json(
        &env.app,
        Method::PUT,
        "/assessment-settings/rdm",
        Some(SETTINGS_TOKEN),
        None,
        Some(json!({ "sumatifTypes": ["DAILY", "FINAL"], "sasType": "FINAL" })),
    )
    .await?;
    assert_eq!(overlap_status, StatusCode::BAD_REQUEST);

    let (ok_status, updated) = send_json(
        &env.app,
        Method::PUT,
        "/assessment-settings/rdm",
        Some(SETTINGS_TOKEN),
        None,
        Some(json!({ "sumatifTypes": ["DAILY", "ASSIGNMENT"], "sasType": "MIDTERM" })),
    )
    .await?;
    assert_eq!(ok_status, StatusCode::OK);
    assert_eq!(updated["data"]["sasType"], "MIDTERM");
    assert_eq!(
        updated["data"]["sumatifTypes"],
        json!(["DAILY", "ASSIGNMENT"])
    );

    let (forbidden, _) = send_json(
        &env.app,
        Method::GET,
        "/assessment-settings/rdm",
        Some(TEACHER_TOKEN),
        None,
        None,
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn candidates_enforces_strict_assert_teaches_and_groups_items(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool.clone(), "IX.A", "Informatika", &[]).await?;
    seed_item(
        &pool,
        env.ta_id,
        "UH 1",
        "DAILY",
        100.0,
        Some("Bab 1"),
        Some(75),
    )
    .await?;
    seed_item(&pool, env.ta_id, "Tugas 1", "ASSIGNMENT", 50.0, None, None).await?;
    seed_item(&pool, env.ta_id, "UAS", "FINAL", 100.0, None, Some(70)).await?;

    let uri = format!(
        "/assessment-items/rdm/candidates?teachingAssignmentId={}",
        env.ta_id
    );
    let (other_status, _) =
        send_json(&env.app, Method::GET, &uri, Some(OTHER_TOKEN), None, None).await?;
    assert_eq!(other_status, StatusCode::FORBIDDEN);

    let (no_emp_status, _) =
        send_json(&env.app, Method::GET, &uri, Some(NO_EMP_TOKEN), None, None).await?;
    assert_eq!(no_emp_status, StatusCode::FORBIDDEN);

    let (ok_status, body) =
        send_json(&env.app, Method::GET, &uri, Some(TEACHER_TOKEN), None, None).await?;
    assert_eq!(ok_status, StatusCode::OK);
    let sumatif = body["data"]["sumatif"]
        .as_array()
        .ok_or("missing sumatif array")?;
    assert_eq!(sumatif.len(), 2);
    assert_eq!(sumatif[0]["name"], "Tugas 1");
    assert_eq!(sumatif[1]["name"], "UH 1");
    let sas = body["data"]["sas"].as_array().ok_or("missing sas array")?;
    assert_eq!(sas.len(), 1);
    assert_eq!(sas[0]["name"], "UAS");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn workbook_export_verified_with_calamine_and_overflow_header(pool: PgPool) -> TestResult {
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let enr_b = make_enrollment(
        cls_id,
        sem_id,
        Some("260002"),
        Some("123456789012345678"),
        "Budi",
        "ACTIVE",
    );
    let enr_a = make_enrollment(
        cls_id,
        sem_id,
        Some("260001"),
        Some("0143909888"),
        "Ahmad",
        "ACTIVE",
    );
    let env = setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Qur’an",
        &[enr_b.clone(), enr_a.clone()],
    )
    .await?;

    let mut first_item_id = Uuid::nil();
    for idx in 1..=17_u32 {
        let id = seed_item(
            &pool,
            env.ta_id,
            &format!("UH {idx:02}"),
            "DAILY",
            20.0,
            Some("Tajwid"),
            Some(75),
        )
        .await?;
        if idx == 1 {
            first_item_id = id;
        }
    }
    seed_score(&pool, enr_a.id, first_item_id, Some(17.5), None).await?;
    seed_score(&pool, enr_b.id, first_item_id, Some(10.0), Some(18.0)).await?;

    let uri = format!(
        "/assessment-items/rdm/workbook?teachingAssignmentId={}&kind=sumatif",
        env.ta_id
    );
    let (status, headers, bytes) = send_raw(&env.app, &uri, TEACHER_TOKEN).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-type"], XLSX_MIME);
    assert_eq!(headers["x-rdm-items-not-included"], "2");
    let disp = headers["content-disposition"].to_str()?;
    assert!(disp.contains("Nilai Sumatif-IX.A-Qur_an.xlsx"));
    assert!(disp.contains("Qur%E2%80%99an.xlsx"));

    let mut xlsx: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
    assert_eq!(xlsx.sheet_names().len(), 15);
    assert_eq!(xlsx.sheet_names()[0], "SUM 1");
    assert_eq!(xlsx.sheet_names()[14], "SUM 15");
    let range = xlsx.worksheet_range("SUM 1")?;
    assert_eq!(
        range.get_value((0, 0)),
        Some(&Data::String("Nilai Sumatif".to_owned()))
    );
    assert_eq!(
        range.get_value((1, 1)),
        Some(&Data::String("UH 01".to_owned()))
    );
    assert_eq!(
        range.get_value((1, 4)),
        Some(&Data::String("IX.A/Qur’an".to_owned()))
    );
    assert_eq!(
        range.get_value((2, 1)),
        Some(&Data::String("Tajwid".to_owned()))
    );
    assert_eq!(range.get_value((4, 2)).and_then(DataType::as_i64), Some(75));
    assert_eq!(
        range.get_value((5, 3)),
        Some(&Data::String("Nisn".to_owned()))
    );
    assert_eq!(
        range.get_value((6, 4)),
        Some(&Data::String("Ahmad".to_owned()))
    );
    assert_eq!(
        range.get_value((6, 3)),
        Some(&Data::String("0143909888".to_owned()))
    );
    assert_eq!(range.get_value((6, 5)).and_then(DataType::as_i64), Some(88));
    assert_eq!(
        range.get_value((7, 4)),
        Some(&Data::String("Budi".to_owned()))
    );
    assert_eq!(
        range.get_value((7, 3)),
        Some(&Data::String("123456789012345678".to_owned()))
    );
    assert_eq!(range.get_value((7, 5)).and_then(DataType::as_i64), Some(90));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fill_patches_template_in_place_preserving_styles_and_supporting_item_ids(
    pool: PgPool,
) -> TestResult {
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let enr_a = make_enrollment(
        cls_id,
        sem_id,
        Some("260001"),
        Some("0143909888"),
        "Ahmad",
        "ACTIVE",
    );
    let env = setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Informatika",
        std::slice::from_ref(&enr_a),
    )
    .await?;

    let item1 = seed_item(
        &pool,
        env.ta_id,
        "Tugas & Praktik <1>",
        "DAILY",
        100.0,
        Some("Algoritma & \"Dasar\""),
        Some(72),
    )
    .await?;
    let item2 = seed_item(&pool, env.ta_id, "UH 2", "ASSIGNMENT", 100.0, None, None).await?;
    seed_score(&pool, enr_a.id, item1, Some(85.0), None).await?;

    let template = build_styled_template(
        "sumatif",
        "IX.A/Informatika",
        &[("260001", "0143909888", "Ahmad")],
    )?;
    let orig_xml = read_zip_entry_string(&template, "xl/worksheets/sheet1.xml")?;
    let ta_str = env.ta_id.to_string();
    let item1_str = item1.to_string();

    let (status, body) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str), ("itemIds[]", &item1_str)],
        Some(("file", "Template.xlsx", XLSX_MIME, &template)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["fileName"], "Template - terisi.xlsx");
    assert_eq!(
        body["data"]["summary"]["sheets"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        body["data"]["summary"]["itemsNotSent"][0]["id"],
        item2.to_string()
    );

    let patched_bytes = BASE64.decode(
        body["data"]["fileBase64"]
            .as_str()
            .ok_or("missing fileBase64")?,
    )?;
    let patched_xml = read_zip_entry_string(&patched_bytes, "xl/worksheets/sheet1.xml")?;
    assert!(patched_xml.contains("t=\"inlineStr\""));
    assert!(patched_xml.contains("s=\""));
    assert!(orig_xml.contains("<sheetProtection") && patched_xml.contains("<sheetProtection"));

    let mut xlsx: Xlsx<_> = Xlsx::new(Cursor::new(patched_bytes))?;
    let range = xlsx.worksheet_range("SUM 1")?;
    assert_eq!(
        range.get_value((1, 1)),
        Some(&Data::String("Tugas & Praktik <1>".to_owned()))
    );
    assert_eq!(
        range.get_value((2, 1)),
        Some(&Data::String("Algoritma & \"Dasar\"".to_owned()))
    );
    assert_eq!(range.get_value((4, 2)).and_then(DataType::as_i64), Some(72));
    assert_eq!(range.get_value((6, 5)).and_then(DataType::as_i64), Some(85));

    let (plain_status, _) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str), ("itemIds", &item1_str)],
        Some(("file", "Template.xlsx", XLSX_MIME, &template)),
    )
    .await?;
    assert_eq!(plain_status, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn import_preview_and_confirm_preserves_adjusted_score_and_long_numeric_nisn(
    pool: PgPool,
) -> TestResult {
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let enr_a = make_enrollment(
        cls_id,
        sem_id,
        Some("260001"),
        Some("0143909888"),
        "Ahmad",
        "ACTIVE",
    );
    let enr_b = make_enrollment(
        cls_id,
        sem_id,
        None,
        Some("123456789012345678"),
        "Budi",
        "ACTIVE",
    );
    let env = setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Informatika",
        &[enr_a.clone(), enr_b.clone()],
    )
    .await?;

    let existing_id = seed_item(
        &pool,
        env.ta_id,
        "UH 1",
        "DAILY",
        20.0,
        Some("Lama"),
        Some(70),
    )
    .await?;
    seed_score(&pool, enr_a.id, existing_id, Some(15.0), Some(19.5)).await?;
    seed_score(&pool, enr_b.id, existing_id, Some(14.0), None).await?;

    let raw_tpl = build_styled_template(
        "sumatif",
        "IX.A/Informatika",
        &[
            ("260001", "0143909888", "Ahmad"),
            ("", "123456789012345678", "Budi"),
        ],
    )?;
    let sheet1 = "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>\
        <row r=\"2\"><c r=\"B2\" t=\"inlineStr\"><is><t>uh 1</t></is></c><c r=\"E2\" t=\"inlineStr\"><is><t>IX.A/Informatika</t></is></c></row>\
        <row r=\"3\"><c r=\"B3\" t=\"inlineStr\"><is><t>Materi Baru</t></is></c></row>\
        <row r=\"5\"><c r=\"C5\" t=\"inlineStr\"><is><t>&gt; 75 (Tuntas)</t></is></c></row>\
        <row r=\"7\"><c r=\"C7\" t=\"inlineStr\"><is><t>260001</t></is></c><c r=\"F7\"><v>85</v></c></row>\
        <row r=\"8\"><c r=\"D8\"><v>123456789012345678</v></c></row>\
        </sheetData></worksheet>";
    let sheet2 = "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>\
        <row r=\"2\"><c r=\"B2\" t=\"inlineStr\"><is><t>Proyek Baru</t></is></c><c r=\"E2\" t=\"inlineStr\"><is><t>IX.A/Informatika</t></is></c></row>\
        <row r=\"8\"><c r=\"D8\"><v>123456789012345678</v></c><c r=\"F8\"><v>92</v></c></row>\
        </sheetData></worksheet>";
    let wb_bytes = replace_zip_entry(
        &replace_zip_entry(&raw_tpl, "xl/worksheets/sheet1.xml", sheet1.as_bytes())?,
        "xl/worksheets/sheet2.xml",
        sheet2.as_bytes(),
    )?;
    let ta_str = env.ta_id.to_string();

    let (prev_status, prev) = send_multipart(
        &env.app,
        "/assessment-items/rdm/import/preview",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "import.xlsx", XLSX_MIME, &wb_bytes)),
    )
    .await?;
    assert_eq!(prev_status, StatusCode::OK);
    assert_eq!(prev["data"]["invalidValues"], json!([]));
    assert_eq!(prev["data"]["unmatchedRows"], json!([]));
    assert_eq!(prev["data"]["sheets"][0]["action"], "update");
    assert_eq!(prev["data"]["sheets"][0]["scoresToWrite"], 1);
    assert_eq!(prev["data"]["sheets"][1]["action"], "create");
    assert_eq!(prev["data"]["sheets"][1]["scoresToWrite"], 1);

    let (imp_status, imp) = send_multipart(
        &env.app,
        "/assessment-items/rdm/import",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "import.xlsx", XLSX_MIME, &wb_bytes)),
    )
    .await?;
    assert_eq!(imp_status, StatusCode::OK);
    assert_eq!(imp["data"]["itemsCreated"], 1);
    assert_eq!(imp["data"]["itemsUpdated"], 1);
    assert_eq!(imp["data"]["scoresWritten"], 2);

    let (score_a, adj_a): (Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT score, adjusted_score FROM student_scores \
         WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(enr_a.id)
    .bind(existing_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(score_a, Some(17.0));
    assert_eq!(adj_a, Some(19.5));

    let score_b: Option<f64> = sqlx::query_scalar(
        "SELECT score FROM student_scores WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(enr_b.id)
    .bind(existing_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(score_b, Some(14.0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn review_focus_single_entry_zip_bomb_rejected(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool, "IX.A", "Informatika", &[]).await?;
    let ta_str = env.ta_id.to_string();
    let template = build_styled_template("sas", "IX.A/Informatika", &[])?;
    let big_payload = "A".repeat(31 * 1024 * 1024);
    let bomb_xml = format!(
        "<worksheet><sheetData><row r=\"2\"><c r=\"B2\" t=\"inlineStr\"><is><t>{big_payload}</t></is></c></row></sheetData></worksheet>"
    );
    let bomb = replace_zip_entry(&template, "xl/worksheets/sheet1.xml", bomb_xml.as_bytes())?;
    assert!(bomb.len() < 2 * 1024 * 1024);

    for uri in [
        "/assessment-items/rdm/fill",
        "/assessment-items/rdm/import/preview",
        "/assessment-items/rdm/import",
    ] {
        let (status, body) = send_multipart(
            &env.app,
            uri,
            TEACHER_TOKEN,
            &[("teachingAssignmentId", &ta_str)],
            Some(("file", "bomb.xlsx", XLSX_MIME, &bomb)),
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["message"], "File terlalu besar setelah diekstrak");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn review_focus_upload_limits_and_utf8_filename_rejected(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool, "IX.A", "Informatika", &[]).await?;
    let ta_str = env.ta_id.to_string();

    let over_2mib = vec![0_u8; 2 * 1024 * 1024 + 1];
    let (status_2mib, body_2mib) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "too-big.xlsx", XLSX_MIME, &over_2mib)),
    )
    .await?;
    assert_eq!(status_2mib, StatusCode::BAD_REQUEST);
    assert_eq!(body_2mib["message"], "Ukuran file maksimal 2 MB");

    let over_3mib = vec![0_u8; 3 * 1024 * 1024 + 1];
    let (status_3mib, _) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "huge.xlsx", XLSX_MIME, &over_3mib)),
    )
    .await?;
    assert_eq!(status_3mib, StatusCode::PAYLOAD_TOO_LARGE);

    let (status_chunked_3mib, chunked_body) = send_multipart_chunked(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "huge-chunked.xlsx", XLSX_MIME, &over_3mib)),
    )
    .await?;
    assert_eq!(status_chunked_3mib, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(chunked_body["statusCode"], 413);

    for (uri, filename, mime) in [
        ("/assessment-items/rdm/fill", "Qur’.xls", XLSX_MIME),
        (
            "/assessment-items/rdm/import/preview",
            "Qur’.xls",
            XLSX_MIME,
        ),
        (
            "/assessment-items/rdm/import/preview",
            "notes.xlsx",
            "text/csv",
        ),
    ] {
        let (status, _) = send_multipart(
            &env.app,
            uri,
            TEACHER_TOKEN,
            &[("teachingAssignmentId", &ta_str)],
            Some(("file", filename, mime, b"a,b")),
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

#[test]
fn domain_utf8_multibyte_filename_does_not_panic() {
    assert!(!has_xlsx_extension("Qur’.xls"));
    assert!(has_xlsx_extension("Qur’.XLSX"));
    assert_eq!(build_filled_file_name("Qur’.xls"), "Qur’.xls - terisi.xlsx");
    assert_eq!(build_filled_file_name("Qur’.XLSX"), "Qur’ - terisi.xlsx");
}

#[sqlx::test(migrations = "./migrations")]
async fn review_focus_cumulative_zip_bomb_and_import_endpoint_rejected(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool, "IX.A", "Informatika", &[]).await?;
    let ta_str = env.ta_id.to_string();
    let template = build_styled_template("sumatif", "IX.A/Informatika", &[])?;

    let chunk = "A".repeat(11 * 1024 * 1024);
    let shared = format!("<sst><si><t>{chunk}</t></si></sst>");
    let sheet = format!(
        "<worksheet><sheetData><row r=\"2\"><c r=\"B2\" t=\"inlineStr\"><is><t>{chunk}</t></is></c></row></sheetData></worksheet>"
    );
    let cumulative = upsert_zip_entries(
        &template,
        &[
            ("xl/sharedStrings.xml", shared.as_bytes()),
            ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
            ("xl/worksheets/sheet2.xml", sheet.as_bytes()),
        ],
    )?;
    assert!(cumulative.len() < 2 * 1024 * 1024);

    let (status_import, body_import) = send_multipart(
        &env.app,
        "/assessment-items/rdm/import",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "cumulative.xlsx", XLSX_MIME, &cumulative)),
    )
    .await?;
    assert_eq!(status_import, StatusCode::BAD_REQUEST);
    assert_eq!(
        body_import["message"],
        "File terlalu besar setelah diekstrak"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn all_rdm_endpoints_enforce_strict_assert_teaches(pool: PgPool) -> TestResult {
    let env = setup_rdm_env(pool, "IX.A", "Informatika", &[]).await?;
    let ta_str = env.ta_id.to_string();
    let tpl = build_styled_template("sas", "IX.A/Informatika", &[])?;

    for token in [OTHER_TOKEN, NO_EMP_TOKEN] {
        let wb_uri =
            format!("/assessment-items/rdm/workbook?teachingAssignmentId={ta_str}&kind=sas");
        let (wb_status, _, _) = send_raw(&env.app, &wb_uri, token).await?;
        assert_eq!(wb_status, StatusCode::FORBIDDEN);

        for uri in [
            "/assessment-items/rdm/fill",
            "/assessment-items/rdm/import/preview",
            "/assessment-items/rdm/import",
        ] {
            let (status, _) = send_multipart(
                &env.app,
                uri,
                token,
                &[("teachingAssignmentId", &ta_str)],
                Some(("file", "sas.xlsx", XLSX_MIME, &tpl)),
            )
            .await?;
            assert_eq!(status, StatusCode::FORBIDDEN);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fill_repatch_keeps_single_cell_and_preserves_original_style(pool: PgPool) -> TestResult {
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let enr_a = make_enrollment(
        cls_id,
        sem_id,
        Some("260001"),
        Some("0143909888"),
        "Ahmad",
        "ACTIVE",
    );
    let env = setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Informatika",
        std::slice::from_ref(&enr_a),
    )
    .await?;
    let item_id = seed_item(
        &pool,
        env.ta_id,
        "PH 1",
        "DAILY",
        100.0,
        Some("Bab 1"),
        Some(70),
    )
    .await?;
    seed_score(&pool, enr_a.id, item_id, Some(71.0), None).await?;

    let tpl = build_styled_template(
        "sumatif",
        "IX.A/Informatika",
        &[("260001", "0143909888", "Ahmad")],
    )?;
    let orig_xml = read_zip_entry_string(&tpl, "xl/worksheets/sheet1.xml")?;
    let orig_f7_style = extract_cell_style_attr(&orig_xml, "F7").ok_or("missing orig F7 style")?;
    let ta_str = env.ta_id.to_string();

    let (s1, b1) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "t.xlsx", XLSX_MIME, &tpl)),
    )
    .await?;
    assert_eq!(s1, StatusCode::OK);
    let first_bytes = BASE64.decode(b1["data"]["fileBase64"].as_str().ok_or("missing b64")?)?;

    sqlx::query("UPDATE assessment_items SET name = 'PH 1 Baru' WHERE id = $1")
        .bind(item_id)
        .execute(&pool)
        .await?;
    sqlx::query("UPDATE student_scores SET score = 88 WHERE assessment_item_id = $1")
        .bind(item_id)
        .execute(&pool)
        .await?;

    let (s2, b2) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "t.xlsx", XLSX_MIME, &first_bytes)),
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);
    let second_bytes = BASE64.decode(b2["data"]["fileBase64"].as_str().ok_or("missing b64")?)?;
    let patched_xml = read_zip_entry_string(&second_bytes, "xl/worksheets/sheet1.xml")?;
    assert_eq!(patched_xml.matches("r=\"F7\"").count(), 1);
    assert_eq!(
        extract_cell_style_attr(&patched_xml, "F7"),
        Some(orig_f7_style)
    );

    let mut xlsx: Xlsx<_> = Xlsx::new(Cursor::new(second_bytes))?;
    let range = xlsx.worksheet_range("SUM 1")?;
    assert_eq!(
        range.get_value((1, 1)),
        Some(&Data::String("PH 1 Baru".to_owned()))
    );
    assert_eq!(range.get_value((6, 5)).and_then(DataType::as_i64), Some(88));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fill_warns_on_e2_mismatch_and_rejects_overlong_or_invalid_sas(pool: PgPool) -> TestResult {
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let enr_a = make_enrollment(
        cls_id,
        sem_id,
        Some("1001"),
        Some("0011111111"),
        "Ahmad",
        "ACTIVE",
    );
    let env = setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Informatika",
        std::slice::from_ref(&enr_a),
    )
    .await?;
    let ta_str = env.ta_id.to_string();

    let long_name = format!("A{}", "a".repeat(50));
    seed_item(&pool, env.ta_id, &long_name, "DAILY", 100.0, None, None).await?;
    let sum_tpl = build_styled_template(
        "sumatif",
        "IX.B/Informatika",
        &[("1001", "0011111111", "Ahmad")],
    )?;
    let (too_long, _) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "sum.xlsx", XLSX_MIME, &sum_tpl)),
    )
    .await?;
    assert_eq!(too_long, StatusCode::BAD_REQUEST);

    let sas_tpl = build_styled_template(
        "sas",
        "IX.B/Informatika",
        &[("1001", "0011111111", "Ahmad")],
    )?;
    let (zero_sas, _) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "sas.xlsx", XLSX_MIME, &sas_tpl)),
    )
    .await?;
    assert_eq!(zero_sas, StatusCode::BAD_REQUEST);

    seed_item(
        &pool,
        env.ta_id,
        "UAS Ganjil",
        "FINAL",
        100.0,
        None,
        Some(75),
    )
    .await?;
    let (ok_sas, sas_body) = send_multipart(
        &env.app,
        "/assessment-items/rdm/fill",
        TEACHER_TOKEN,
        &[("teachingAssignmentId", &ta_str)],
        Some(("file", "sas.xlsx", XLSX_MIME, &sas_tpl)),
    )
    .await?;
    assert_eq!(ok_sas, StatusCode::OK);
    assert_eq!(sas_body["data"]["summary"]["kind"], "sas");
    assert!(sas_body["data"]["summary"]["classSubjectWarning"].is_string());
    Ok(())
}

#[test]
fn openapi_includes_all_seven_rdm_operations() -> TestResult {
    let doc = serde_json::to_value(assessment_service::openapi::build_openapi_document())?;
    let paths = doc["paths"].as_object().ok_or("missing openapi paths")?;
    assert!(paths["/assessment-settings/rdm"]["get"].is_object());
    assert!(paths["/assessment-settings/rdm"]["put"].is_object());
    assert!(paths["/assessment-items/rdm/candidates"]["get"].is_object());
    assert!(paths["/assessment-items/rdm/workbook"]["get"].is_object());
    assert!(paths["/assessment-items/rdm/fill"]["post"].is_object());
    assert!(paths["/assessment-items/rdm/import/preview"]["post"].is_object());
    assert!(paths["/assessment-items/rdm/import"]["post"].is_object());
    Ok(())
}
