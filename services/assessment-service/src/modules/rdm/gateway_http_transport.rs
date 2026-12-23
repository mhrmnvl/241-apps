use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use platform_core::error::Refusal;
use reqwest::header::{CONTENT_TYPE, COOKIE, SET_COOKIE};
use reqwest::{Client, Method, Response};
use serde_json::{Map, Value, json};

use super::gateway::{RdmClassWeights, RdmGatewayError, RdmStep};
use super::gateway_form::{encode_rdm_form, percent_encode};

const FORM_CONTENT_TYPE: &str = "application/x-www-form-urlencoded; charset=UTF-8";

pub(super) enum JsonOutcome {
    Ok(Value),
    Refused(String),
}

pub(super) fn json_number_f64(value: Option<&Value>) -> Option<f64> {
    match value? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub(super) fn json_usize(value: Option<&Value>) -> usize {
    match value {
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(0),
        Some(Value::String(s)) => s.trim().parse::<usize>().unwrap_or(0),
        _ => 0,
    }
}

pub(super) fn weight_json_value(value: f64) -> Value {
    if value.is_finite() && (value - value.trunc()).abs() < 1e-9 {
        #[expect(clippy::cast_possible_truncation, reason = "integer weight value")]
        return json!(value as i64);
    }
    json!(value)
}

pub(super) fn extract_weights(bobot: &Value) -> Result<RdmClassWeights, RdmGatewayError> {
    let err = || RdmGatewayError::new(RdmStep::Rows, "RDM_WEIGHTS_NOT_SET");
    let bk = bobot.get("bobotkelas").ok_or_else(err)?;
    let summative = json_number_f64(bk.get("harian")).ok_or_else(err)?;
    let final_weight = json_number_f64(bk.get("paspat")).ok_or_else(err)?;
    Ok(RdmClassWeights {
        summative,
        final_weight,
    })
}

pub(super) struct HttpRdmTransport {
    base_url: String,
    client: Client,
    cookies: Mutex<HashMap<String, String>>,
    electives: Mutex<HashMap<String, bool>>,
}

impl HttpRdmTransport {
    pub(super) fn new(base_url: String, client: Client) -> Self {
        Self {
            base_url,
            client,
            cookies: Mutex::new(HashMap::new()),
            electives: Mutex::new(HashMap::new()),
        }
    }

    pub(super) fn set_elective(&self, rdm_class_id: String, elective: bool) {
        self.electives
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(rdm_class_id, elective);
    }

    pub(super) fn is_elective(&self, rdm_class_id: &str) -> bool {
        self.electives
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(rdm_class_id)
            .copied()
            .unwrap_or(false)
    }

    fn cookie_header(&self, rdm_class_id: Option<&str>) -> Option<String> {
        let guard = self.cookies.lock().unwrap_or_else(PoisonError::into_inner);
        let mut pairs: Vec<String> = guard.iter().map(|(k, v)| format!("{k}={v}")).collect();
        if let Some(id) = rdm_class_id {
            pairs.push(format!("selectkelas={}", percent_encode(id)));
        }
        (!pairs.is_empty()).then(|| pairs.join("; "))
    }

    fn store_cookies(&self, resp: &Response) {
        let mut guard = self.cookies.lock().unwrap_or_else(PoisonError::into_inner);
        for val in resp.headers().get_all(SET_COOKIE) {
            if let Ok(line) = val.to_str()
                && let Some(pair) = line.split(';').next()
                && let Some((name, cookie_val)) = pair.split_once('=')
                && !name.trim().is_empty()
            {
                guard.insert(name.trim().to_owned(), cookie_val.to_owned());
            }
        }
    }

    pub(super) async fn send_request(
        &self,
        step: RdmStep,
        method: Method,
        path: &str,
        content_type: Option<&str>,
        body: Option<Vec<u8>>,
        rdm_class_id: Option<&str>,
    ) -> Result<Response, RdmGatewayError> {
        let mut req = self
            .client
            .request(method, format!("{}/{path}", self.base_url))
            .header("x-requested-with", "XMLHttpRequest");
        if let Some(ct) = content_type {
            req = req.header(CONTENT_TYPE, ct);
        }
        if let Some(cookie) = self.cookie_header(rdm_class_id) {
            req = req.header(COOKIE, cookie);
        }
        if let Some(bytes) = body {
            req = req.body(bytes);
        }
        let resp = req
            .send()
            .await
            .map_err(|_| RdmGatewayError::new(step, "RDM_UNREACHABLE"))?;
        self.store_cookies(&resp);
        if !resp.status().is_success() {
            return Err(RdmGatewayError::from_refusal(
                step,
                Refusal::new("RDM_HTTP_ERROR").with("status", resp.status().as_u16()),
            ));
        }
        Ok(resp)
    }

    pub(super) async fn parse_json_outcome(
        step: RdmStep,
        resp: Response,
    ) -> Result<JsonOutcome, RdmGatewayError> {
        let is_json = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("json"));
        if !is_json {
            return Err(RdmGatewayError::new(step, "RDM_REPLY_UNKNOWN"));
        }
        let value: Value = resp
            .json()
            .await
            .map_err(|_| RdmGatewayError::new(step, "RDM_REPLY_UNKNOWN"))?;
        if !value.is_object() {
            return Err(RdmGatewayError::new(step, "RDM_REPLY_UNKNOWN"));
        }
        if value.get("success").and_then(Value::as_bool) == Some(false) {
            let msg = value
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("success=false");
            return Ok(JsonOutcome::Refused(msg.to_owned()));
        }
        Ok(JsonOutcome::Ok(value))
    }

    pub(super) async fn post_form_outcome(
        &self,
        step: RdmStep,
        path: &str,
        form: &Map<String, Value>,
        rdm_class_id: Option<&str>,
    ) -> Result<JsonOutcome, RdmGatewayError> {
        let encoded = encode_rdm_form(form).into_bytes();
        let resp = self
            .send_request(
                step,
                Method::POST,
                path,
                Some(FORM_CONTENT_TYPE),
                Some(encoded),
                rdm_class_id,
            )
            .await?;
        Self::parse_json_outcome(step, resp).await
    }

    pub(super) async fn post_form(
        &self,
        step: RdmStep,
        path: &str,
        form: &Map<String, Value>,
        rdm_class_id: Option<&str>,
    ) -> Result<Value, RdmGatewayError> {
        match self
            .post_form_outcome(step, path, form, rdm_class_id)
            .await?
        {
            JsonOutcome::Ok(v) => Ok(v),
            JsonOutcome::Refused(msg) => Err(RdmGatewayError::refused(step, &msg)),
        }
    }
}
