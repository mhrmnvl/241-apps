use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use reqwest::{Client, redirect};
use serde_json::{Map, Value, json};

use super::gateway::{
    RdmClassEntry, RdmClassWeights, RdmGateway, RdmGatewayError, RdmImportResult, RdmReportRow,
    RdmRows, RdmSession, RdmStep, RdmTemplateKind,
};
use super::gateway_form::percent_encode;
use super::gateway_http_ops as ops;
use super::gateway_http_transport::{HttpRdmTransport, extract_weights, weight_json_value};
use super::report_rows::{RdmGradesReply, RdmStudent, compute_rdm_report_rows};

const DEFAULT_TIMEOUT_SECS: u64 = 30;

struct HttpRdmSession {
    transport: HttpRdmTransport,
}

#[async_trait]
impl RdmSession for HttpRdmSession {
    async fn classes(&self) -> Result<Vec<RdmClassEntry>, RdmGatewayError> {
        ops::classes(&self.transport).await
    }

    async fn template(
        &self,
        kind: RdmTemplateKind,
        rdm_class_id: &str,
    ) -> Result<Vec<u8>, RdmGatewayError> {
        ops::template(&self.transport, kind, rdm_class_id).await
    }

    async fn import_workbook(
        &self,
        kind: RdmTemplateKind,
        rdm_class_id: &str,
        file: &[u8],
        file_name: &str,
    ) -> Result<RdmImportResult, RdmGatewayError> {
        ops::import_workbook(&self.transport, kind, rdm_class_id, file, file_name).await
    }

    async fn rows(&self, rdm_class_id: &str) -> Result<RdmRows, RdmGatewayError> {
        let enc = percent_encode(rdm_class_id);
        let empty = Map::new();
        let students_val = self
            .transport
            .post_form(
                RdmStep::Rows,
                &format!("guru/kelas/datasiswa/{enc}"),
                &empty,
                Some(rdm_class_id),
            )
            .await?;
        let weights_val = self
            .transport
            .post_form(
                RdmStep::Rows,
                &format!("guru/kelas/bobot/{enc}"),
                &empty,
                Some(rdm_class_id),
            )
            .await?;
        let grades_val = self
            .transport
            .post_form(
                RdmStep::Rows,
                "guru/pengetahuan/sumatif",
                &empty,
                Some(rdm_class_id),
            )
            .await?;
        let students: Vec<RdmStudent> = students_val
            .get("data")
            .filter(|v| !v.is_null())
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|_| RdmGatewayError::new(RdmStep::Rows, "Balasan RDM tidak dikenali"))?
            .unwrap_or_default();
        let bobot = weights_val.get("bobot").ok_or_else(|| {
            RdmGatewayError::new(RdmStep::Rows, "Bobot kelas di RDM belum diatur")
        })?;
        let weights = extract_weights(bobot)?;
        let grades: RdmGradesReply = serde_json::from_value(grades_val)
            .map_err(|_| RdmGatewayError::new(RdmStep::Rows, "Balasan RDM tidak dikenali"))?;
        let elective = self.transport.is_elective(rdm_class_id);
        Ok(compute_rdm_report_rows(
            &students, &grades, weights, elective,
        ))
    }

    async fn send(&self, rdm_class_id: &str, rows: &[RdmReportRow]) -> Result<(), RdmGatewayError> {
        let items: Vec<Value> = rows
            .iter()
            .map(|row| {
                json!({
                    "siswa_id": row.student_id,
                    "rapor": row.score,
                    "predikat": row.predicate,
                    "desc": row.description,
                    "desc_min": row.guidance_description,
                })
            })
            .collect();
        let mut form = Map::new();
        form.insert("kirimnilai".to_owned(), Value::Array(items));
        form.insert("selectKelas".to_owned(), json!(rdm_class_id));
        self.transport
            .post_form(
                RdmStep::Send,
                "guru/pengetahuan/kirimnilai",
                &form,
                Some(rdm_class_id),
            )
            .await?;
        Ok(())
    }

    async fn cancel_send(&self, rdm_class_id: &str) -> Result<(), RdmGatewayError> {
        let mut form = Map::new();
        form.insert("kirimnilai".to_owned(), Value::Array(Vec::new()));
        form.insert("selectKelas".to_owned(), json!(rdm_class_id));
        self.transport
            .post_form(
                RdmStep::Cancel,
                "guru/pengetahuan/batalnilai",
                &form,
                Some(rdm_class_id),
            )
            .await?;
        Ok(())
    }

    async fn save_weights(
        &self,
        rdm_class_id: &str,
        weights: RdmClassWeights,
    ) -> Result<(), RdmGatewayError> {
        let enc = percent_encode(rdm_class_id);
        let current = self
            .transport
            .post_form(
                RdmStep::Weights,
                &format!("guru/kelas/bobot/{enc}"),
                &Map::new(),
                Some(rdm_class_id),
            )
            .await?;
        let mut form = current
            .get("bobot")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let mut bk = form
            .get("bobotkelas")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        bk.insert("harian".to_owned(), weight_json_value(weights.summative));
        bk.insert("paspat".to_owned(), weight_json_value(weights.final_weight));
        form.insert("bobotkelas".to_owned(), Value::Object(bk));
        self.transport
            .post_form(
                RdmStep::Weights,
                &format!("guru/kelas/savebobot/{enc}"),
                &form,
                Some(rdm_class_id),
            )
            .await?;
        Ok(())
    }
}

pub struct HttpRdmGateway {
    base_url: String,
    client: Client,
}

impl HttpRdmGateway {
    pub fn new(base_url: impl Into<String>) -> Result<Self, AppError> {
        let client = Client::builder()
            .redirect(redirect::Policy::none())
            .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .build()
            .map_err(|err| AppError::internal(format!("failed to build RDM HTTP client: {err}")))?;
        Ok(Self {
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            client,
        })
    }
}

#[async_trait]
impl RdmGateway for HttpRdmGateway {
    async fn open_session(
        &self,
        username: &str,
        password: &str,
    ) -> Result<Box<dyn RdmSession>, RdmGatewayError> {
        let transport = HttpRdmTransport::new(self.base_url.clone(), self.client.clone());
        ops::login(&transport, username, password).await?;
        Ok(Box::new(HttpRdmSession { transport }))
    }
}
