use std::time::Duration;

use async_trait::async_trait;
use jiff::Timestamp;
use reqwest::StatusCode;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};

use crate::config::{ConfigError, optional_string, required_string};
use crate::error::AppError;
use crate::storage::sigv4::{self, SigV4Input};

#[derive(Debug, Clone)]
pub struct S3StorageConfig {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl S3StorageConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            endpoint: required_string("S3_ENDPOINT")?,
            region: optional_string("S3_REGION", "us-east-1"),
            bucket: required_string("S3_BUCKET")?,
            access_key_id: required_string("S3_ACCESS_KEY_ID")?,
            secret_access_key: required_string("S3_SECRET_ACCESS_KEY")?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

#[async_trait]
pub trait ObjectStoragePort: Send + Sync {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError>;
    async fn get(&self, key: &str) -> Result<StoredObject, AppError>;
    async fn delete(&self, key: &str) -> Result<(), AppError>;
}

#[derive(Clone)]
pub struct HttpS3Storage {
    http: reqwest::Client,
    cfg: S3StorageConfig,
    timeout: Duration,
}

impl HttpS3Storage {
    pub fn new(http: reqwest::Client, cfg: S3StorageConfig, timeout: Duration) -> Self {
        Self { http, cfg, timeout }
    }

    fn build_url(&self, key: &str) -> Result<reqwest::Url, AppError> {
        let clean_bucket = self.cfg.bucket.trim_matches('/');
        let clean_key = key.trim_start_matches('/');
        if clean_bucket.is_empty() || clean_key.is_empty() {
            return Err(AppError::bad_request(
                "Bucket dan key objek S3 tidak boleh kosong",
            ));
        }
        let encoded_bucket = sigv4::encode_s3_key(clean_bucket);
        let encoded_key = sigv4::encode_s3_key(clean_key);
        let raw = format!(
            "{}/{encoded_bucket}/{encoded_key}",
            self.cfg.endpoint.trim_end_matches('/')
        );
        reqwest::Url::parse(&raw).map_err(|err| {
            tracing::error!(error = %err, "invalid S3 object URL");
            AppError::internal("Konfigurasi endpoint S3 tidak valid")
        })
    }

    async fn send_signed(
        &self,
        method: reqwest::Method,
        url: &reqwest::Url,
        content_type: Option<&str>,
        payload: Vec<u8>,
    ) -> Result<reqwest::Response, AppError> {
        let signed = sigv4::sign_request(&SigV4Input {
            method: method.as_str(),
            url,
            content_type,
            payload: &payload,
            region: &self.cfg.region,
            access_key_id: &self.cfg.access_key_id,
            secret_access_key: &self.cfg.secret_access_key,
            timestamp: Timestamp::now(),
        })?;

        let mut req = self
            .http
            .request(method.clone(), url.clone())
            .header(AUTHORIZATION, signed.authorization)
            .header("x-amz-date", signed.amz_date)
            .header("x-amz-content-sha256", signed.payload_sha256)
            .timeout(self.timeout);

        if let Some(ct) = content_type {
            req = req.header(CONTENT_TYPE, ct);
        }
        if method == reqwest::Method::PUT || !payload.is_empty() {
            req = req.body(payload);
        }

        req.send().await.map_err(|err| {
            tracing::error!(url = %url, error = %err, "S3 storage request failed");
            AppError::service_unavailable("Layanan penyimpanan objek sedang tidak dapat dihubungi")
        })
    }
}

#[async_trait]
impl ObjectStoragePort for HttpS3Storage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        let url = self.build_url(key)?;
        let resp = self
            .send_signed(reqwest::Method::PUT, &url, Some(content_type), bytes)
            .await?;
        if !resp.status().is_success() {
            tracing::error!(
                url = %url,
                status = resp.status().as_u16(),
                "S3 PUT returned non-2xx"
            );
            return Err(AppError::service_unavailable(
                "Layanan penyimpanan objek gagal menyimpan file",
            ));
        }
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        let url = self.build_url(key)?;
        let resp = self
            .send_signed(reqwest::Method::GET, &url, None, Vec::new())
            .await?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Err(AppError::not_found("Objek penyimpanan tidak ditemukan"));
        }
        if !resp.status().is_success() {
            tracing::error!(
                url = %url,
                status = resp.status().as_u16(),
                "S3 GET returned non-2xx"
            );
            return Err(AppError::service_unavailable(
                "Layanan penyimpanan objek gagal mengambil file",
            ));
        }
        let content_type = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_owned();
        let bytes = resp.bytes().await.map_err(|err| {
            tracing::error!(url = %url, error = %err, "S3 GET body read failed");
            AppError::service_unavailable("Respons layanan penyimpanan objek tidak valid")
        })?;
        Ok(StoredObject {
            bytes: bytes.to_vec(),
            content_type,
        })
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let url = self.build_url(key)?;
        let resp = self
            .send_signed(reqwest::Method::DELETE, &url, None, Vec::new())
            .await?;
        if resp.status().is_success() || resp.status() == StatusCode::NOT_FOUND {
            return Ok(());
        }
        tracing::error!(
            url = %url,
            status = resp.status().as_u16(),
            "S3 DELETE returned unexpected status"
        );
        Err(AppError::service_unavailable(
            "Layanan penyimpanan objek gagal menghapus file",
        ))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use wiremock::matchers::{body_bytes, header, header_exists, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn test_client(endpoint: &str) -> HttpS3Storage {
        HttpS3Storage::new(
            reqwest::Client::new(),
            S3StorageConfig {
                endpoint: endpoint.to_owned(),
                region: "us-east-1".to_owned(),
                bucket: "test-bucket".to_owned(),
                access_key_id: "ak-test".to_owned(),
                secret_access_key: "sk-test".to_owned(),
            },
            Duration::from_secs(2),
        )
    }

    #[tokio::test]
    async fn put_sends_signed_path_style_request() -> TestResult {
        let server = MockServer::start().await;
        let payload = b"%PDF-1.7\nhello".to_vec();
        Mock::given(method("PUT"))
            .and(path("/test-bucket/cases/item%201.pdf"))
            .and(header("content-type", "application/pdf"))
            .and(header_exists("x-amz-date"))
            .and(header(
                "x-amz-content-sha256",
                "79d6a59e1f914ed60b8216fcec3f3732c959e1636527e68c415bb52c1ef4ee79",
            ))
            .and(header_exists("authorization"))
            .and(body_bytes(payload.clone()))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let storage = test_client(&server.uri());
        storage
            .put("cases/item 1.pdf", payload, "application/pdf")
            .await?;

        let requests = server
            .received_requests()
            .await
            .ok_or("missing received requests")?;
        let auth = requests[0]
            .headers
            .get("authorization")
            .ok_or("missing authorization")?
            .to_str()?;
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=ak-test/"));
        assert!(auth.contains("/us-east-1/s3/aws4_request"));
        Ok(())
    }

    #[tokio::test]
    async fn get_returns_object_on_200_and_not_found_on_404() -> TestResult {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/test-bucket/img.png"))
            .and(header_exists("x-amz-date"))
            .and(header_exists("x-amz-content-sha256"))
            .and(header_exists("authorization"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "image/png")
                    .set_body_bytes(vec![1, 2, 3, 4]),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/test-bucket/missing.png"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let storage = test_client(&server.uri());
        let obj = storage.get("img.png").await?;
        assert_eq!(obj.bytes, vec![1, 2, 3, 4]);
        assert_eq!(obj.content_type, "image/png");

        let err = storage
            .get("missing.png")
            .await
            .err()
            .ok_or("expected not found")?;
        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
        Ok(())
    }

    #[tokio::test]
    async fn delete_treats_204_200_and_404_as_success() -> TestResult {
        let server = MockServer::start().await;
        for (key, status) in [("a.png", 204), ("b.png", 200), ("c.png", 404)] {
            Mock::given(method("DELETE"))
                .and(path(format!("/test-bucket/{key}")))
                .and(header_exists("x-amz-date"))
                .and(header_exists("authorization"))
                .respond_with(ResponseTemplate::new(status))
                .mount(&server)
                .await;
        }

        let storage = test_client(&server.uri());
        storage.delete("a.png").await?;
        storage.delete("b.png").await?;
        storage.delete("c.png").await?;
        Ok(())
    }

    #[tokio::test]
    async fn returns_503_on_upstream_500() -> TestResult {
        let server = MockServer::start().await;
        for verb in ["PUT", "GET", "DELETE"] {
            Mock::given(method(verb))
                .and(path("/test-bucket/fail.bin"))
                .respond_with(ResponseTemplate::new(500))
                .mount(&server)
                .await;
        }

        let storage = test_client(&server.uri());
        assert_eq!(
            storage
                .put("fail.bin", b"abc".to_vec(), "application/octet-stream")
                .await
                .err()
                .ok_or("expected put 503")?
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            storage
                .get("fail.bin")
                .await
                .err()
                .ok_or("expected get 503")?
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            storage
                .delete("fail.bin")
                .await
                .err()
                .ok_or("expected delete 503")?
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );

        Ok(())
    }

    #[tokio::test]
    async fn returns_503_on_network_error_and_timeout() -> TestResult {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let closed_addr = listener.local_addr()?;
        drop(listener);
        let dead = test_client(&format!("http://{closed_addr}"));
        assert_eq!(
            dead.get("any.bin")
                .await
                .err()
                .ok_or("expected network 503")?
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/test-bucket/slow.bin"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_millis(200)))
            .mount(&server)
            .await;
        let fast_timeout = HttpS3Storage::new(
            reqwest::Client::new(),
            S3StorageConfig {
                endpoint: server.uri(),
                region: "us-east-1".to_owned(),
                bucket: "test-bucket".to_owned(),
                access_key_id: "ak-test".to_owned(),
                secret_access_key: "sk-test".to_owned(),
            },
            Duration::from_millis(25),
        );
        assert_eq!(
            fast_timeout
                .get("slow.bin")
                .await
                .err()
                .ok_or("expected timeout 503")?
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        Ok(())
    }

    #[test]
    fn from_env_requires_s3_endpoint_when_unset() {
        if std::env::var("S3_ENDPOINT").is_err() {
            assert!(matches!(
                S3StorageConfig::from_env(),
                Err(ConfigError::Missing("S3_ENDPOINT"))
            ));
        }
    }
}
