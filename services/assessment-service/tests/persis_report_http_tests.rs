mod common;
mod persis_report_http_tests {
    pub(crate) mod class;
    pub(crate) mod fixture;
}
#[path = "report_cards_and_rapor_tests/helpers.rs"]
mod world_helpers;

use axum::http::StatusCode;
use common::TestResult;
use persis_report_http_tests::class::{OPERATOR, download, setup, stored_packages, upload};
use persis_report_http_tests::fixture::{
    PackageOptions, build_package, column, zip_entry, zip_names,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use world_helpers::{get, put};

#[sqlx::test(migrations = "./migrations")]
async fn an_uploaded_package_shows_where_each_score_comes_from(pool: PgPool) -> TestResult {
    let class = setup(pool.clone()).await?;
    let status_url = format!("{}/status", class.url);
    let (status, body) = get(&class.ctx.app, &status_url, OPERATOR).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({ "package": null, "subjects": [], "programs": [] })
    );

    let package = build_package(&PackageOptions::default())?;
    let (status, body) = upload(&class.ctx.app, &class.url, "paket.zip", &package).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["package"]["packageCode"], "PKT-FIXTURE1");
    assert_eq!(
        body["data"]["subjects"],
        json!([
            { "persisName": "Tafsir", "sourceSubject": "Tafsir Al-Qur'an", "teacher": "Asep Hidayat, S.Pd.I",
              "scored": 2, "total": 3, "state": "incomplete" },
            { "persisName": "Tahsin dan Tahfiz", "sourceSubject": "Tahfidz", "teacher": "Lulu",
              "scored": 3, "total": 3, "state": "ready" },
            { "persisName": "Hadis Adab", "sourceSubject": null, "teacher": null,
              "scored": 0, "total": 3, "state": "unmapped" },
        ])
    );
    assert_eq!(
        body["data"]["programs"],
        json!([
            { "name": "Daurah Santri", "counts": { "MT": 1, "ST": 1, "BS": 1 } },
            { "name": "Daurah Ramadhan", "counts": { "TB": 3 } },
            { "name": "Pembiasaan Membersihkan Lingkungan Satuan Pendidikan",
              "counts": { "MT": 1, "BS": 1, "BD": 1 } },
        ])
    );
    let (_, again) = get(&class.ctx.app, &status_url, OPERATOR).await?;
    assert_eq!(again["data"], body["data"]);

    upload(&class.ctx.app, &class.url, "paket.zip", &package).await?;
    assert_eq!(stored_packages(&pool).await?, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_filled_package_holds_scores_teacher_sentences_and_categories(
    pool: PgPool,
) -> TestResult {
    let class = setup(pool).await?;
    let filled_url = format!("{}/filled", class.url);
    let (status, _, _) = download(&class.ctx.app, &filled_url).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let package = build_package(&PackageOptions::default())?;
    upload(&class.ctx.app, &class.url, "paket.zip", &package).await?;
    let (status, disposition, bytes) = download(&class.ctx.app, &filled_url).await?;
    assert_eq!(status, StatusCode::OK);
    assert!(
        disposition.contains("Rapor_Digital_PKT-FIXTURE1_7A.zip"),
        "{disposition}"
    );
    let program_file = "Program Unggulan/Program_Unggulan_7_A.xlsx";
    assert_eq!(
        zip_names(&bytes)?,
        [
            "Mapel/01_MTS_TAFSIR.xlsx",
            "Mapel/02_MTS_TAHSIN.xlsx",
            program_file,
            "RINGKASAN.txt"
        ]
    );

    let subject = zip_entry(&bytes, "Mapel/01_MTS_TAFSIR.xlsx")?;
    assert_eq!(
        column(&subject, "Nilai Mapel", 5, &[2, 3, 4])?,
        ["72", "0", ""]
    );
    assert_eq!(
        column(&subject, "Deskripsi Mapel", 2, &[10])?,
        ["Asep Hidayat, S.Pd.I"]
    );
    assert_eq!(
        column(&subject, "Acuan Nilai", 4, &[6, 9])?,
        [
            "Belum memahami materi Tafsir, perlu bimbingan lebih lanjut.",
            "Memahami materi Tafsir dengan baik."
        ]
    );
    let programs = zip_entry(&bytes, program_file)?;
    for (sheet, expected) in [
        ("PU01", ["MT", "ST", "BS"]),
        ("PU02", ["TB", "TB", "TB"]),
        ("PU03", ["MT", "BS", "BD"]),
        ("PU06", ["TB", "TB", "TB"]),
    ] {
        assert_eq!(
            column(&programs, sheet, 7, &[2, 3, 4])?,
            expected,
            "{sheet}"
        );
    }
    let summary = String::from_utf8(zip_entry(&bytes, "RINGKASAN.txt")?)?;
    assert!(
        summary.contains("Tafsir: belum lengkap (2/3)\r\n"),
        "{summary}"
    );
    assert!(
        summary.contains("Hadis Adab: tidak dipetakan (0/3), tidak disertakan"),
        "{summary}"
    );

    let original = zip_entry(&package, "Mapel/01_MTS_TAFSIR.xlsx")?;
    let mut changed = Vec::new();
    for name in zip_names(&original)? {
        let (before, after) = (zip_entry(&original, &name)?, zip_entry(&subject, &name)?);
        if before != after {
            let text = String::from_utf8(after)?;
            assert!(
                text.contains("<sheetProtection") || text.contains("fullCalcOnLoad=\"1\""),
                "{name}"
            );
            changed.push(name);
        }
    }
    assert_eq!(
        changed,
        [
            "xl/workbook.xml",
            "xl/worksheets/sheet1.xml",
            "xl/worksheets/sheet2.xml",
            "xl/worksheets/sheet3.xml"
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_package_of_another_class_or_other_students_is_refused(pool: PgPool) -> TestResult {
    let class = setup(pool.clone()).await?;
    for options in [
        PackageOptions {
            class_name: "7-B",
            ..PackageOptions::default()
        },
        PackageOptions {
            semester: "Genap",
            ..PackageOptions::default()
        },
    ] {
        let (status, body) = upload(
            &class.ctx.app,
            &class.url,
            "p.zip",
            &build_package(&options)?,
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "PERSIS_PACKAGE_OTHER_CLASS");
        assert_eq!(body["data"]["packageSemester"], options.semester);
    }
    let options = PackageOptions {
        student_numbers: &["0012", "0045", "0099"],
        ..PackageOptions::default()
    };
    let (status, body) = upload(
        &class.ctx.app,
        &class.url,
        "p.zip",
        &build_package(&options)?,
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "PERSIS_PACKAGE_STUDENTS_DIFFER");
    assert_eq!(
        body["data"],
        json!({ "onlyInPackage": "0099", "onlyInClass": "0078" })
    );
    assert_eq!(stored_packages(&pool).await?, 0);

    let package = build_package(&PackageOptions::default())?;
    upload(&class.ctx.app, &class.url, "p.zip", &package).await?;
    class
        .ctx
        .world
        .write()
        .await
        .enrollments
        .remove(&class.last_student);
    let (status, _, bytes) = download(&class.ctx.app, &format!("{}/filled", class.url)).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(body["code"], "PERSIS_PACKAGE_STUDENTS_DIFFER");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn files_that_are_no_package_are_refused(pool: PgPool) -> TestResult {
    let class = setup(pool).await?;
    let newer = build_package(&PackageOptions {
        template_version: 4,
        ..PackageOptions::default()
    })?;
    let subject_only = zip_entry(
        &build_package(&PackageOptions::default())?,
        "Mapel/01_MTS_TAFSIR.xlsx",
    )?;
    for file in [b"not a zip".as_slice(), &newer, &subject_only] {
        let (status, body) = upload(&class.ctx.app, &class.url, "p.zip", file).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "NOT_PERSIS_PACKAGE");
    }
    let (status, body) = upload(&class.ctx.app, &class.url, "p.xlsx", &subject_only).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "INVALID_FILE_TYPE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_setting_has_defaults_and_refuses_gaps(pool: PgPool) -> TestResult {
    let class = setup(pool).await?;
    let uri = "/persis-reports/setting";
    let (_, body) = get(&class.ctx.app, uri, OPERATOR).await?;
    let mut setting = body["data"].clone();
    assert_eq!(setting["subjectMapping"].as_array().map(Vec::len), Some(16));
    assert_eq!(
        setting["subjectMapping"][1],
        json!({ "persisName": "Tafsir", "appSubject": "Tafsir Al-Qur'an" })
    );
    assert_eq!(setting["aboveTargetMin"], 85);
    assert_eq!(setting["onTargetMin"], 70);

    setting["subjectMapping"][1]["appSubject"] = json!("Salah Ketik");
    setting["bandDescriptions"][1]["descriptions"][0] = json!("  Perlu belajar lagi. ");
    setting["onTargetMin"] = json!(65);
    let (status, saved) = put(&class.ctx.app, uri, OPERATOR, setting.clone()).await?;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (_, body) = get(&class.ctx.app, uri, OPERATOR).await?;
    assert_eq!(body["data"], saved["data"]);
    assert_eq!(
        body["data"]["bandDescriptions"][1]["descriptions"][0],
        "Perlu belajar lagi."
    );
    let package = build_package(&PackageOptions::default())?;
    let (_, body) = upload(&class.ctx.app, &class.url, "p.zip", &package).await?;
    assert_eq!(body["data"]["subjects"][0]["state"], "unmapped");
    assert_eq!(body["data"]["subjects"][0]["sourceSubject"], "Salah Ketik");

    let mut blank = setting.clone();
    blank["bandDescriptions"][0]["descriptions"][2] = json!(" ");
    let mut short = setting.clone();
    short["bandDescriptions"][0]["descriptions"] = json!(["a"]);
    for (broken, code) in [
        (blank, "PERSIS_BANDS_INCOMPLETE"),
        (short, "PERSIS_BANDS_INCOMPLETE"),
    ] {
        let (status, body) = put(&class.ctx.app, uri, OPERATOR, broken).await?;
        assert_eq!(
            (status, body["code"].as_str()),
            (StatusCode::BAD_REQUEST, Some(code))
        );
    }
    for (above, on) in [(70, 70), (101, 70), (85, -1)] {
        setting["aboveTargetMin"] = json!(above);
        setting["onTargetMin"] = json!(on);
        let (status, body) = put(&class.ctx.app, uri, OPERATOR, setting.clone()).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "PERSIS_TARGETS_INVALID");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_class_list_has_the_layout_of_persis(pool: PgPool) -> TestResult {
    let class = setup(pool).await?;
    let (status, disposition, bytes) =
        download(&class.ctx.app, &format!("{}/roster", class.url)).await?;
    assert_eq!(status, StatusCode::OK);
    assert!(
        disposition.contains("Daftar_Siswa_7A.xlsx"),
        "{disposition}"
    );
    assert_eq!(
        column(&bytes, "Roster Santri", 1, &[1, 2, 4])?,
        ["NIS", "0012", "0078"]
    );
    assert_eq!(
        column(&bytes, "Roster Santri", 2, &[1, 4])?,
        ["Nama Santri", "Candra"]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_permission_opens_the_pages(pool: PgPool) -> TestResult {
    let class = setup(pool).await?;
    for path in [
        "/persis-reports/setting".to_owned(),
        format!("{}/status", class.url),
        format!("{}/roster", class.url),
        format!("{}/filled", class.url),
    ] {
        let (status, _) = get(&class.ctx.app, &path, Some("teacher")).await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
    }
    Ok(())
}
