use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OAuthIntent {
    Signin,
    Signup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OAuthRealm {
    Applicant,
    Sso,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthOutcome {
    SignupCreated,
    SignupExisting,
    SignupDisabled,
    StaffAccount,
}

impl OAuthOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SignupCreated => "signup-created",
            Self::SignupExisting => "signup-existing",
            Self::SignupDisabled => "signup-disabled",
            Self::StaffAccount => "staff-account",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedOAuthState {
    pub origin: Option<String>,
    pub intent: OAuthIntent,
    pub realm: OAuthRealm,
}

#[derive(Serialize, Deserialize)]
struct RawOAuthState {
    origin: String,
    #[serde(default)]
    intent: Option<String>,
    #[serde(default)]
    realm: Option<String>,
}

pub fn normalize_origin(value: &str) -> Option<String> {
    reqwest::Url::parse(value)
        .ok()
        .map(|u| u.origin().ascii_serialization())
}

pub fn resolve_redirect_origin(redirect: Option<&str>, allowlist: &[String]) -> Option<String> {
    let origin = normalize_origin(redirect?)?;
    allowlist
        .iter()
        .filter_map(|item| normalize_origin(item))
        .any(|allowed| allowed == origin)
        .then_some(origin)
}

pub fn encode_oauth_state(origin: &str, intent: OAuthIntent, realm: OAuthRealm) -> String {
    let payload = RawOAuthState {
        origin: origin.to_owned(),
        intent: Some(match intent {
            OAuthIntent::Signin => "signin".to_owned(),
            OAuthIntent::Signup => "signup".to_owned(),
        }),
        realm: Some(match realm {
            OAuthRealm::Applicant => "applicant".to_owned(),
            OAuthRealm::Sso => "sso".to_owned(),
        }),
    };
    let bytes = serde_json::to_vec(&payload).unwrap_or_default();
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn decode_oauth_state(state: Option<&str>) -> DecodedOAuthState {
    let Some(raw) = state.filter(|s| !s.is_empty()) else {
        return DecodedOAuthState {
            origin: None,
            intent: OAuthIntent::Signin,
            realm: OAuthRealm::Applicant,
        };
    };
    if let Ok(bytes) = URL_SAFE_NO_PAD.decode(raw)
        && let Ok(parsed) = serde_json::from_slice::<RawOAuthState>(&bytes)
    {
        return DecodedOAuthState {
            origin: Some(parsed.origin),
            intent: if parsed.intent.as_deref() == Some("signup") {
                OAuthIntent::Signup
            } else {
                OAuthIntent::Signin
            },
            realm: if parsed.realm.as_deref() == Some("sso") {
                OAuthRealm::Sso
            } else {
                OAuthRealm::Applicant
            },
        };
    }
    DecodedOAuthState {
        origin: Some(raw.to_owned()),
        intent: OAuthIntent::Signin,
        realm: OAuthRealm::Applicant,
    }
}

pub fn build_callback_url(
    origin: Option<&str>,
    fallback_url: &str,
    profile_incomplete: bool,
    outcome: Option<OAuthOutcome>,
) -> String {
    let base = if outcome == Some(OAuthOutcome::SignupDisabled) {
        origin
            .and_then(|o| reqwest::Url::parse(&format!("{}/", o.trim_end_matches('/'))).ok())
            .or_else(|| reqwest::Url::parse(fallback_url).ok())
    } else {
        origin
            .and_then(|o| {
                reqwest::Url::parse(&format!("{}/oauth/callback", o.trim_end_matches('/'))).ok()
            })
            .or_else(|| reqwest::Url::parse(fallback_url).ok())
    };
    let Some(mut url) = base else {
        return fallback_url.to_owned();
    };
    {
        let mut q = url.query_pairs_mut();
        if outcome == Some(OAuthOutcome::SignupDisabled) {
            q.append_pair("signup", "1");
            q.append_pair(
                "profileIncomplete",
                if profile_incomplete { "true" } else { "false" },
            );
        } else {
            q.append_pair(
                "profileIncomplete",
                if profile_incomplete { "true" } else { "false" },
            );
            if let Some(oc) = outcome {
                q.append_pair("oauthOutcome", oc.as_str());
            }
        }
    }
    url.into()
}
