use std::collections::BTreeMap;

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{FromRequest, Request};
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PatchField<T> {
    #[default]
    Unchanged,
    Clear,
    Set(T),
}

impl<T> PatchField<T> {
    pub fn is_changed(&self) -> bool {
        !matches!(self, Self::Unchanged)
    }

    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Set(value) => Some(value),
            Self::Unchanged | Self::Clear => None,
        }
    }
}

impl PatchField<String> {
    #[must_use]
    pub fn normalize(self) -> Self {
        match self {
            Self::Unchanged => Self::Unchanged,
            Self::Clear => Self::Clear,
            Self::Set(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    Self::Clear
                } else {
                    Self::Set(trimmed.to_owned())
                }
            }
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for PatchField<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Option::<T>::deserialize(deserializer)? {
            Some(value) => Ok(Self::Set(value)),
            None => Ok(Self::Clear),
        }
    }
}

pub struct PatchBody<T> {
    pub input: T,
    pub fields: Vec<String>,
}

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for PatchBody<T> {
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let (parts, body) = request.into_parts();
        let bytes = Bytes::from_request(Request::from_parts(parts.clone(), body), state)
            .await
            .map_err(IntoResponse::into_response)?;
        let fields = field_names(&bytes);
        let Json(input) = Json::from_request(Request::from_parts(parts, Body::from(bytes)), state)
            .await
            .map_err(IntoResponse::into_response)?;
        Ok(Self { input, fields })
    }
}

fn field_names(body: &[u8]) -> Vec<String> {
    let names: BTreeMap<String, Value> = serde_json::from_slice(body).unwrap_or_default();
    names
        .into_keys()
        .filter(|name| name.len() <= 40 && name.bytes().all(|byte| byte.is_ascii_alphabetic()))
        .collect()
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use axum::http::header::CONTENT_TYPE;

    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Change {
        birth_date: Option<String>,
    }

    async fn read(body: &str) -> Result<PatchBody<Change>, StatusCode> {
        let request = Request::builder()
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        PatchBody::from_request(request, &())
            .await
            .map_err(|answer| answer.status())
    }

    #[tokio::test]
    async fn patch_body_lists_field_names_without_values() {
        let body = r#"{"birthDate":"2011-04-12","3204011111111111":1,"note":null}"#;
        let change = read(body).await;
        assert!(change.is_ok_and(|change| {
            change.fields == ["birthDate", "note"]
                && change.input.birth_date.as_deref() == Some("2011-04-12")
        }));
    }

    #[tokio::test]
    async fn patch_body_refuses_what_json_refuses() {
        assert_eq!(read("{").await.err(), Some(StatusCode::BAD_REQUEST));
        let wrong_type = read(r#"{"birthDate":1}"#).await.err();
        assert_eq!(wrong_type, Some(StatusCode::UNPROCESSABLE_ENTITY));
    }
}
