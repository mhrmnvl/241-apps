use std::collections::HashSet;

use assessment_service::modules::rdm::cipher::RdmCredentialCipher;
use assessment_service::modules::rdm::gateway::{
    RdmClassEntry, RdmClassWeights, RdmGateway, RdmGatewayError, RdmImportResult, RdmReportRow,
    RdmStep, RdmTemplateKind,
};
use assessment_service::modules::rdm::gateway_form::{build_multipart_upload, encode_rdm_form};
use assessment_service::modules::rdm::gateway_html::parse_login_page;
use assessment_service::modules::rdm::gateway_http::HttpRdmGateway;
use assessment_service::modules::rdm::match_class::{RdmClassMatch, match_rdm_class};
use assessment_service::modules::rdm::report_rows::{
    RdmGradesReply, RdmStudent, compute_rdm_report_rows,
};
use serde_json::json;
use wiremock::matchers::{body_string_contains, header, header_regex, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PASSWORD: &str = "rahasia-guru-123";
const IXA: &str = "YWphci1peGE+/w==:a2V5";
const IXA_ENC: &str = "YWphci1peGE%2B%2Fw%3D%3D%3Aa2V5";

fn fixture(name: &str) -> String {
    let dir = format!(
        "{}/tests/fixtures/rdm-http/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&dir).unwrap_or_default()
}

fn json_ok(body: String) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.into_bytes(), "application/json")
}

async fn mount_login(server: &MockServer, login_body: String) {
    Mock::given(method("GET"))
        .and(path("/"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("login-page.html").into_bytes(), "text/html")
                .insert_header("set-cookie", "_revision=20261212; path=/"),
        )
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/login/dologin"))
        .and(header("x-requested-with", "XMLHttpRequest"))
        .and(header_regex("cookie", "_revision=20261212"))
        .and(body_string_contains("csrf_token=csrf-token-1"))
        .and(body_string_contains("tahunajaran=ta-2026"))
        .and(body_string_contains("semester=sem-1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(login_body.into_bytes(), "application/json")
                .insert_header(
                    "set-cookie",
                    "rdmData=session-abc; Max-Age=86400; path=/; secure; HttpOnly",
                ),
        )
        .mount(server)
        .await;
}

async fn mount_class_routes(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/guru/getkelas"))
        .and(header_regex("cookie", "rdmData=session-abc"))
        .respond_with(json_ok(fixture("teacher-classes.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/datasiswa/{IXA_ENC}")))
        .and(header_regex("cookie", &format!("selectkelas={IXA_ENC}")))
        .respond_with(json_ok(fixture("class-students.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/bobot/{IXA_ENC}")))
        .and(header_regex("cookie", &format!("selectkelas={IXA_ENC}")))
        .respond_with(json_ok(fixture("class-weights.json")))
        .mount(server)
        .await;
}

#[test]
fn cipher_roundtrip_tamper_and_nodejs_vector() -> TestResult {
    let cipher = RdmCredentialCipher::new([7_u8; 32]);
    let debug = format!("{cipher:?}");
    assert!(!debug.contains("7, 7, 7"));
    let nodejs_token = "v1.CQkJCQkJCQkJCQkJ.Wm1p5jF/RYYKTJCnNnLXRA==.VeTs9c2ZoEzHF7lNy9uR7A==";
    assert_eq!(cipher.decrypt(nodejs_token)?, PASSWORD);
    let enc = cipher.encrypt(PASSWORD)?;
    assert_eq!(cipher.decrypt(&enc)?, PASSWORD);
    let parts: Vec<&str> = enc.split('.').collect();
    assert_eq!((parts.len(), parts[0]), (4, "v1"));
    assert!(
        cipher
            .decrypt(&format!("v2.{}.{}.{}", parts[1], parts[2], parts[3]))
            .is_err()
    );
    let mut bad_ct = parts[3].to_owned();
    let replacement = if bad_ct.starts_with('A') { 'B' } else { 'A' };
    bad_ct.replace_range(0..1, &replacement.to_string());
    assert!(
        cipher
            .decrypt(&format!("v1.{}.{}.{bad_ct}", parts[1], parts[2]))
            .is_err()
    );
    assert!(cipher.decrypt("v1.only.three").is_err());
    Ok(())
}

#[test]
fn form_encoding_multipart_and_html_parsing_match_legacy() -> TestResult {
    let nested = json!({
        "kirimnilai": [{ "siswa_id": "1", "rapor": "82" }],
        "selectKelas": "x"
    });
    assert_eq!(
        encode_rdm_form(nested.as_object().ok_or("map")?),
        "kirimnilai%5B0%5D%5Brapor%5D=82&kirimnilai%5B0%5D%5Bsiswa_id%5D=1&selectKelas=x"
    );
    let empties = json!({ "a": null, "c": 0, "kirimnilai": [], "tags": ["x", "y"] });
    assert_eq!(
        encode_rdm_form(empties.as_object().ok_or("map")?),
        "a=&c=0&tags%5B%5D=x&tags%5B%5D=y"
    );
    let spaces = json!({ "desc": "Sangat baik & rapi" });
    assert_eq!(
        encode_rdm_form(spaces.as_object().ok_or("map")?),
        "desc=Sangat%20baik%20%26%20rapi"
    );
    let mp = build_multipart_upload("bnd123", "nilai.xlsx", b"PK\x03\x04");
    let mp_str = String::from_utf8_lossy(&mp);
    assert!(mp_str.contains(
        "--bnd123\r\nContent-Disposition: form-data; name=\"file\"; filename=\"nilai.xlsx\""
    ));
    assert!(mp_str.contains("\r\n--bnd123--\r\n"));
    let parsed = parse_login_page(&fixture("login-page.html")).ok_or("login page")?;
    assert_eq!(
        (
            parsed.csrf_token.as_str(),
            parsed.tahun_ajaran.as_str(),
            parsed.semester.as_str()
        ),
        ("csrf-token-1", "ta-2026", "sem-1")
    );
    assert!(parse_login_page("<html>no form</html>").is_none());
    Ok(())
}

#[test]
fn match_rdm_class_covers_normalization_fallback_and_errors() {
    let entry = |id: &str, cls: &str, sub: &str| RdmClassEntry {
        rdm_class_id: id.to_owned(),
        class_name: cls.to_owned(),
        subject_name: sub.to_owned(),
    };
    let entries = vec![
        entry("a", "VIII.A", "Seni dan Budaya"),
        entry("b", "IX.A", "Informatika"),
    ];
    assert_eq!(
        match_rdm_class(&entries, "ix-a", " informatika "),
        RdmClassMatch::Matched(entries[1].clone())
    );
    assert_eq!(
        match_rdm_class(&entries, "VIII-A", "Prakarya"),
        RdmClassMatch::Matched(entries[0].clone())
    );
    assert_eq!(
        match_rdm_class(&entries, "IX.B", "Informatika"),
        RdmClassMatch::None {
            offered: entries.clone()
        }
    );
    let dup = vec![
        entry("a", "VIII.A", "Seni"),
        entry("b", "VIII.A", "Informatika"),
    ];
    assert_eq!(
        match_rdm_class(&dup, "VIII-A", "Prakarya"),
        RdmClassMatch::Ambiguous { offered: dup }
    );
}

#[test]
fn compute_report_rows_handles_php_empty_arrays_sent_and_electives() -> TestResult {
    let students_wrap: serde_json::Value = serde_json::from_str(&fixture("class-students.json"))?;
    let students: Vec<RdmStudent> = serde_json::from_value(students_wrap["data"].clone())?;
    let unsent: RdmGradesReply = serde_json::from_str(&fixture("grades-unsent.json"))?;
    let weights = RdmClassWeights {
        summative: 60.0,
        final_weight: 40.0,
    };
    let out = compute_rdm_report_rows(&students, &unsent, weights, false);
    assert!(!out.sent);
    assert_eq!(out.rows.len(), 2);
    assert_eq!(
        (out.rows[0].score.as_str(), out.rows[1].score.as_str()),
        ("82", "69")
    );
    assert_eq!(
        out.rows[0].description,
        "Menunjukkan penguasaan yang sangat baik dalam Literasi Digital"
    );
    assert_eq!(
        out.rows[1].guidance_description,
        "Perlu bimbingan dalam Literasi Digital"
    );
    let sent: RdmGradesReply = serde_json::from_str(&fixture("grades-sent.json"))?;
    let out_sent = compute_rdm_report_rows(&students, &sent, weights, false);
    assert!(out_sent.sent);
    assert_eq!(out_sent.rows[0].score, "82");
    let php_empty: RdmGradesReply = serde_json::from_value(json!({
        "komponen": [],
        "datanilai": [],
        "datapredikat": [],
        "datapas": [],
        "datarapor": [],
        "siswapilihan": [{ "siswa_id": "c2lzd2EtMg==" }]
    }))?;
    let elective = compute_rdm_report_rows(&students, &php_empty, weights, true);
    let ids: HashSet<&str> = elective
        .rows
        .iter()
        .map(|r| r.student_id.as_str())
        .collect();
    assert_eq!(ids, HashSet::from(["c2lzd2EtMg=="]));
    assert_eq!(elective.rows[0].score, "0");
    Ok(())
}

#[tokio::test]
async fn gateway_login_classes_rows_and_auth_refusal() -> TestResult {
    let server = MockServer::start().await;
    mount_login(&server, fixture("ok.json")).await;
    mount_class_routes(&server).await;
    Mock::given(method("POST"))
        .and(path("/guru/pengetahuan/sumatif"))
        .respond_with(json_ok(fixture("grades-unsent.json")))
        .mount(&server)
        .await;
    let gw = HttpRdmGateway::new(server.uri())?;
    let session = gw.open_session("guru01", PASSWORD).await?;
    let classes = session.classes().await?;
    assert_eq!(classes.len(), 2);
    assert_eq!(classes[1].rdm_class_id, IXA);
    let rows = session.rows(IXA).await?;
    assert!((rows.weights.summative - 60.0).abs() < 1e-9);
    assert!(!rows.sent);
    assert_eq!(rows.rows[0].score, "82");

    let bad = MockServer::start().await;
    mount_login(&bad, fixture("login-failure.json")).await;
    let bad_gw = HttpRdmGateway::new(bad.uri())?;
    let err = bad_gw
        .open_session("guru01", PASSWORD)
        .await
        .err()
        .ok_or("expected error")?;
    assert_eq!((err.step, err.auth), (RdmStep::Login, true));
    assert_eq!(err.message, "Username dan password tidak sesuai.");
    assert!(!format!("{err:?} {err}").contains(PASSWORD));
    Ok(())
}

async fn mount_write_routes(server: &MockServer) {
    Mock::given(method("GET"))
        .and(path(format!(
            "/guru/pengetahuan/template/sumatif/{IXA_ENC}"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            b"PK_TEST".to_vec(),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/pengetahuan/importnilai/sas/{IXA_ENC}")))
        .respond_with(json_ok(
            r#"{"sukses":27,"gagal":"0","double1":1}"#.to_owned(),
        ))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/savebobot/{IXA_ENC}")))
        .and(body_string_contains("bebanjtm=2"))
        .and(body_string_contains("bobotkelas%5Bharian%5D=70"))
        .and(body_string_contains("bobotkelas%5Bpaspat%5D=30"))
        .and(body_string_contains("bobotkelas%5Bporto%5D=1"))
        .respond_with(json_ok(fixture("ok.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/guru/pengetahuan/batalnilai"))
        .and(body_string_contains(format!("selectKelas={IXA_ENC}")))
        .respond_with(json_ok(fixture("ok.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/guru/pengetahuan/kirimnilai"))
        .and(body_string_contains("kirimnilai%5B0%5D%5Bsiswa_id%5D=s1"))
        .and(body_string_contains("kirimnilai%5B0%5D%5Brapor%5D=88"))
        .respond_with(json_ok(fixture("ok.json")))
        .mount(server)
        .await;
}

#[tokio::test]
async fn gateway_template_import_weights_send_and_cancel() -> TestResult {
    let server = MockServer::start().await;
    mount_login(&server, fixture("ok.json")).await;
    mount_class_routes(&server).await;
    mount_write_routes(&server).await;
    let gw = HttpRdmGateway::new(server.uri())?;
    let session = gw.open_session("guru01", PASSWORD).await?;
    assert_eq!(
        session.template(RdmTemplateKind::Sumatif, IXA).await?,
        b"PK_TEST"
    );
    let imported = session
        .import_workbook(RdmTemplateKind::Sas, IXA, b"x", "a.xlsx")
        .await?;
    assert_eq!(
        imported,
        RdmImportResult {
            imported: 27,
            rejected: 0,
            duplicates: 1
        }
    );
    session
        .save_weights(
            IXA,
            RdmClassWeights {
                summative: 70.0,
                final_weight: 30.0,
            },
        )
        .await?;
    session.cancel_send(IXA).await?;
    session
        .send(
            IXA,
            &[RdmReportRow {
                student_id: "s1".to_owned(),
                nis: "1".to_owned(),
                nisn: "2".to_owned(),
                score: "88".to_owned(),
                predicate: String::new(),
                description: "Baik".to_owned(),
                guidance_description: String::new(),
            }],
        )
        .await?;
    Ok(())
}

async fn mount_error_routes(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/guru/getkelas"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(b"<html></html>".to_vec(), "text/html"),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/guru/pengetahuan/template/sas/{IXA_ENC}")))
        .respond_with(json_ok(fixture("ok.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "/guru/pengetahuan/importnilai/sumatif/{IXA_ENC}"
        )))
        .respond_with(ResponseTemplate::new(500).set_body_string("err"))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/datasiswa/{IXA_ENC}")))
        .respond_with(json_ok(fixture("class-students.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/bobot/{IXA_ENC}")))
        .respond_with(json_ok(fixture("class-weights.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/guru/pengetahuan/sumatif"))
        .respond_with(json_ok(fixture("no-access.json")))
        .mount(server)
        .await;
}

#[tokio::test]
async fn gateway_reports_non_json_http_500_non_spreadsheet_and_refusal() -> TestResult {
    let server = MockServer::start().await;
    mount_login(&server, fixture("ok.json")).await;
    mount_error_routes(&server).await;
    let gw = HttpRdmGateway::new(server.uri())?;
    let session = gw.open_session("guru01", PASSWORD).await?;
    let cls_err: RdmGatewayError = session.classes().await.err().ok_or("classes err")?;
    assert_eq!((cls_err.step, cls_err.auth), (RdmStep::Classes, false));
    let tpl_err = session
        .template(RdmTemplateKind::Sas, IXA)
        .await
        .err()
        .ok_or("tpl err")?;
    assert_eq!((tpl_err.step, tpl_err.auth), (RdmStep::Template, false));
    let imp_err = session
        .import_workbook(RdmTemplateKind::Sumatif, IXA, b"x", "a.xlsx")
        .await
        .err()
        .ok_or("imp err")?;
    assert_eq!((imp_err.step, imp_err.auth), (RdmStep::Import, false));
    let rows_err = session.rows(IXA).await.err().ok_or("rows err")?;
    assert_eq!(rows_err.step, RdmStep::Rows);
    assert_eq!(rows_err.message, "Anda tidak memiliki akses ke data ini.");
    Ok(())
}

#[tokio::test]
async fn gateway_handles_null_nis_null_material_null_data_and_numeric_scores() -> TestResult {
    let server = MockServer::start().await;
    mount_login(&server, fixture("ok.json")).await;
    Mock::given(method("POST"))
        .and(path("/guru/getkelas"))
        .respond_with(json_ok(r#"{"success":true,"data":null}"#.to_owned()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/datasiswa/{IXA_ENC}")))
        .respond_with(json_ok(
            r#"{"success":true,"data":[{"siswa_id":"s1","siswa_nis":null,"siswa_nisn":"0099112233"}]}"#
                .to_owned(),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/bobot/{IXA_ENC}")))
        .respond_with(json_ok(fixture("class-weights.json")))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/guru/pengetahuan/sumatif"))
        .respond_with(json_ok(
            r#"{"success":true,"komponen":[{"komponennilai_id":"k1","komponennilai_materi":null}],"datanilai":{"s1":{"k1":80}},"datapredikat":{"s1":{"k1":2}},"datapas":{"s1":90},"datarapor":[],"siswapilihan":[]}"#
                .to_owned(),
        ))
        .mount(&server)
        .await;
    let gw = HttpRdmGateway::new(server.uri())?;
    let session = gw.open_session("guru01", PASSWORD).await?;
    assert_eq!(session.classes().await?.len(), 0);
    let rows = session.rows(IXA).await?;
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(
        (
            rows.rows[0].nis.as_str(),
            rows.rows[0].nisn.as_str(),
            rows.rows[0].score.as_str()
        ),
        ("", "0099112233", "84")
    );
    Ok(())
}
