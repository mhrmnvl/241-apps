use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use serde::Deserialize;

use crate::config::GoogleOAuthConfig;

const DEFAULT_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const DEFAULT_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEFAULT_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v3/userinfo";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleUserInfo {
    pub provider_user_id: String,
    pub email: String,
    pub email_verified: bool,
    pub hosted_domain: Option<String>,
}

impl GoogleUserInfo {
    pub fn matches_hosted_domain(&self, config: &GoogleOAuthConfig) -> bool {
        config.hosted_domain.as_ref().is_none_or(|expected| {
            self.email_verified
                && self
                    .hosted_domain
                    .as_ref()
                    .is_some_and(|hd| hd.eq_ignore_ascii_case(expected))
        })
    }
}

#[async_trait]
pub trait GoogleOAuthPort: Send + Sync {
    fn authorize_url(
        &self,
        state: Option<&str>,
        callback_override: Option<&str>,
    ) -> Result<String, AppError>;

    async fn exchange_code(
        &self,
        code: &str,
        callback_override: Option<&str>,
    ) -> Result<GoogleUserInfo, AppError>;
}

#[derive(Clone)]
pub struct HttpGoogleOAuthClient {
    http: reqwest::Client,
    cfg: GoogleOAuthConfig,
    auth_url: String,
    token_url: String,
    userinfo_url: String,
    timeout: Duration,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct UserInfoResponse {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    hd: Option<String>,
}

impl HttpGoogleOAuthClient {
    pub fn new(http: reqwest::Client, cfg: GoogleOAuthConfig) -> Self {
        Self {
            http,
            cfg,
            auth_url: DEFAULT_AUTH_URL.to_owned(),
            token_url: DEFAULT_TOKEN_URL.to_owned(),
            userinfo_url: DEFAULT_USERINFO_URL.to_owned(),
            timeout: Duration::from_secs(10),
        }
    }

    #[must_use]
    pub fn with_endpoints(
        mut self,
        auth_url: String,
        token_url: String,
        userinfo_url: String,
    ) -> Self {
        self.auth_url = auth_url;
        self.token_url = token_url;
        self.userinfo_url = userinfo_url;
        self
    }
}

#[async_trait]
impl GoogleOAuthPort for HttpGoogleOAuthClient {
    fn authorize_url(
        &self,
        state: Option<&str>,
        callback_override: Option<&str>,
    ) -> Result<String, AppError> {
        let mut url = reqwest::Url::parse(&self.auth_url)
            .map_err(|_| AppError::internal("invalid Google auth URL"))?;
        let redirect_uri = callback_override.unwrap_or(&self.cfg.callback_url);
        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("client_id", &self.cfg.client_id);
            pairs.append_pair("redirect_uri", redirect_uri);
            pairs.append_pair("response_type", "code");
            pairs.append_pair("scope", "email profile");
            if let Some(domain) = &self.cfg.hosted_domain {
                pairs.append_pair("hd", domain);
            }
            if let Some(st) = state.filter(|s| !s.is_empty()) {
                pairs.append_pair("state", st);
            }
        }
        Ok(url.into())
    }

    async fn exchange_code(
        &self,
        code: &str,
        callback_override: Option<&str>,
    ) -> Result<GoogleUserInfo, AppError> {
        let access_token = self.fetch_access_token(code, callback_override).await?;
        self.fetch_userinfo(&access_token).await
    }
}

impl HttpGoogleOAuthClient {
    async fn fetch_access_token(
        &self,
        code: &str,
        callback_override: Option<&str>,
    ) -> Result<String, AppError> {
        let redirect_uri = callback_override.unwrap_or(&self.cfg.callback_url);
        let resp = self
            .http
            .post(&self.token_url)
            .timeout(self.timeout)
            .form(&[
                ("code", code),
                ("client_id", self.cfg.client_id.as_str()),
                ("client_secret", self.cfg.client_secret.as_str()),
                ("redirect_uri", redirect_uri),
                ("grant_type", "authorization_code"),
            ])
            .send()
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "google token exchange failed");
                AppError::service_unavailable("Gagal menghubungi layanan Google OAuth")
            })?;
        if resp.status().is_server_error() {
            return Err(AppError::service_unavailable(
                "Layanan Google OAuth sedang bermasalah",
            ));
        }
        if !resp.status().is_success() {
            return Err(AppError::unauthorized("Kode otorisasi Google tidak valid"));
        }
        let body: TokenResponse = resp
            .json()
            .await
            .map_err(|_| AppError::unauthorized("Respons token Google tidak valid"))?;
        Ok(body.access_token)
    }

    async fn fetch_userinfo(&self, access_token: &str) -> Result<GoogleUserInfo, AppError> {
        let resp = self
            .http
            .get(&self.userinfo_url)
            .timeout(self.timeout)
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "google userinfo fetch failed");
                AppError::service_unavailable("Gagal membaca profil Google")
            })?;
        if !resp.status().is_success() {
            return Err(AppError::unauthorized("Gagal memverifikasi akun Google"));
        }
        let info: UserInfoResponse = resp
            .json()
            .await
            .map_err(|_| AppError::unauthorized("Respons profil Google tidak valid"))?;
        let email = info
            .email
            .filter(|e| !e.trim().is_empty())
            .ok_or_else(|| AppError::unauthorized("Akun Google Anda tidak memiliki email"))?;
        Ok(GoogleUserInfo {
            provider_user_id: info.sub,
            email,
            email_verified: info.email_verified,
            hosted_domain: info.hd,
        })
    }
}
