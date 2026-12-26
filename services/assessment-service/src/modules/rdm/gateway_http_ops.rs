use reqwest::Method;
use reqwest::header::CONTENT_TYPE;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::gateway::{RdmClassEntry, RdmGatewayError, RdmImportResult, RdmStep, RdmTemplateKind};
use super::gateway_form::{build_multipart_upload, percent_encode};
use super::gateway_html::parse_login_page;
use super::gateway_http_transport::{HttpRdmTransport, JsonOutcome, json_usize};

#[derive(Deserialize)]
struct RdmClassRow {
    ajar_id: String,
    nama_kelas: String,
    mapel_nama: String,
    #[serde(default)]
    mapel_pilihan: Option<String>,
}

pub(super) async fn login(
    transport: &HttpRdmTransport,
    username: &str,
    password: &str,
) -> Result<(), RdmGatewayError> {
    let page = transport
        .send_request(RdmStep::Login, Method::GET, "", None, None, None)
        .await?;
    let html = page
        .text()
        .await
        .map_err(|_| RdmGatewayError::new(RdmStep::Login, "RDM_REPLY_UNKNOWN"))?;
    let fields = parse_login_page(&html)
        .ok_or_else(|| RdmGatewayError::new(RdmStep::Login, "RDM_REPLY_UNKNOWN"))?;
    let mut form = Map::new();
    form.insert("csrf_token".to_owned(), json!(fields.csrf_token));
    form.insert("username".to_owned(), json!(username));
    form.insert("password".to_owned(), json!(password));
    form.insert("tahunajaran".to_owned(), json!(fields.academic_year));
    form.insert("semester".to_owned(), json!(fields.semester));
    match transport
        .post_form_outcome(RdmStep::Login, "login/dologin", &form, None)
        .await?
    {
        JsonOutcome::Refused(msg) => {
            Err(RdmGatewayError::refused(RdmStep::Login, &msg).bad_login())
        }
        JsonOutcome::Ok(v) if v.get("success").and_then(Value::as_bool) == Some(true) => Ok(()),
        JsonOutcome::Ok(_) => {
            Err(RdmGatewayError::new(RdmStep::Login, "RDM_LOGIN_FAILED").bad_login())
        }
    }
}

pub(super) async fn classes(
    transport: &HttpRdmTransport,
) -> Result<Vec<RdmClassEntry>, RdmGatewayError> {
    let reply = transport
        .post_form(RdmStep::Classes, "guru/getkelas", &Map::new(), None)
        .await?;
    let rows: Vec<RdmClassRow> = reply
        .get("data")
        .filter(|v| !v.is_null())
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| RdmGatewayError::new(RdmStep::Classes, "RDM_REPLY_UNKNOWN"))?
        .unwrap_or_default();
    Ok(rows
        .into_iter()
        .map(|row| {
            transport.set_elective(
                row.ajar_id.clone(),
                row.mapel_pilihan.as_deref() == Some("1"),
            );
            RdmClassEntry {
                rdm_class_id: row.ajar_id,
                class_name: row.nama_kelas,
                subject_name: row.mapel_nama,
            }
        })
        .collect())
}

pub(super) async fn template(
    transport: &HttpRdmTransport,
    kind: RdmTemplateKind,
    rdm_class_id: &str,
) -> Result<Vec<u8>, RdmGatewayError> {
    let path = format!(
        "guru/pengetahuan/template/{}/{}",
        kind.as_str(),
        percent_encode(rdm_class_id)
    );
    let resp = transport
        .send_request(
            RdmStep::Template,
            Method::GET,
            &path,
            None,
            None,
            Some(rdm_class_id),
        )
        .await?;
    let ok = resp
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("spreadsheet"));
    if !ok {
        return Err(RdmGatewayError::new(
            RdmStep::Template,
            "RDM_TEMPLATE_MISSING",
        ));
    }
    resp.bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|_| RdmGatewayError::new(RdmStep::Template, "RDM_UNREACHABLE"))
}

pub(super) async fn import_workbook(
    transport: &HttpRdmTransport,
    kind: RdmTemplateKind,
    rdm_class_id: &str,
    file: &[u8],
    file_name: &str,
) -> Result<RdmImportResult, RdmGatewayError> {
    let boundary = format!("----rdm{}", Uuid::new_v4().simple());
    let body = build_multipart_upload(&boundary, file_name, file);
    let ct = format!("multipart/form-data; boundary={boundary}");
    let path = format!(
        "guru/pengetahuan/importnilai/{}/{}",
        kind.as_str(),
        percent_encode(rdm_class_id)
    );
    let resp = transport
        .send_request(
            RdmStep::Import,
            Method::POST,
            &path,
            Some(&ct),
            Some(body),
            Some(rdm_class_id),
        )
        .await?;
    let reply = match HttpRdmTransport::parse_json_outcome(RdmStep::Import, resp).await? {
        JsonOutcome::Ok(v) => v,
        JsonOutcome::Refused(msg) => return Err(RdmGatewayError::refused(RdmStep::Import, &msg)),
    };
    Ok(RdmImportResult {
        imported: json_usize(reply.get("sukses")),
        rejected: json_usize(reply.get("gagal")),
        duplicates: json_usize(reply.get("double1")),
    })
}
