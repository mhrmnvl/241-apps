use assessment_service::modules::rdm::gateway::{
    RdmClassWeights, RdmGateway, RdmGatewayError, RdmImportResult, RdmReportRow, RdmStep,
    RdmTemplateKind,
};
use assessment_service::modules::rdm::gateway_http::HttpRdmGateway;
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::helpers::{
    IXA, IXA_ENC, PASSWORD, TestResult, fixture, json_ok, mount_class_routes, mount_login,
};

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
    assert_eq!(
        err.refusal.data["detail"],
        "Username dan password tidak sesuai."
    );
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
        session.template(RdmTemplateKind::Summative, IXA).await?,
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
        .import_workbook(RdmTemplateKind::Summative, IXA, b"x", "a.xlsx")
        .await
        .err()
        .ok_or("imp err")?;
    assert_eq!((imp_err.step, imp_err.auth), (RdmStep::Import, false));
    let rows_err = session.rows(IXA).await.err().ok_or("rows err")?;
    assert_eq!(rows_err.step, RdmStep::Rows);
    assert_eq!(
        rows_err.refusal.data["detail"],
        "Anda tidak memiliki akses ke data ini."
    );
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
