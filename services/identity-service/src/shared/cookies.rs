use axum::http::header::COOKIE;
use axum::http::{HeaderMap, HeaderValue};
use cookie::time::Duration as CookieDuration;
use cookie::{Cookie, SameSite};
use platform_core::error::AppError;

pub fn app_cookie_name(is_prod: bool) -> &'static str {
    if is_prod {
        "__Host-refresh_token"
    } else {
        "refresh_token"
    }
}

pub fn central_cookie_name(is_prod: bool) -> &'static str {
    if is_prod {
        "__Host-sso_session"
    } else {
        "sso_session"
    }
}

pub fn read_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for raw in headers.get_all(COOKIE) {
        let Ok(header_str) = raw.to_str() else {
            continue;
        };
        for parsed in Cookie::split_parse(header_str) {
            let Ok(entry) = parsed else {
                continue;
            };
            if entry.name() != name {
                continue;
            }
            let val = strip_outer_quotes(entry.value().trim());
            if !val.is_empty() {
                return Some(val.to_owned());
            }
            return None;
        }
    }
    None
}

fn strip_outer_quotes(raw: &str) -> &str {
    raw.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw)
}

pub fn build_session_cookie(
    is_prod: bool,
    name: &str,
    value: &str,
    max_age_secs: i64,
) -> Result<HeaderValue, AppError> {
    let mut builder = Cookie::build((name.to_owned(), value.to_owned()))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path("/")
        .max_age(CookieDuration::seconds(max_age_secs.max(0)));
    if is_prod {
        builder = builder.secure(true);
    }
    let rendered = builder.build().to_string();
    HeaderValue::from_str(&rendered).map_err(|err| AppError::internal(err.to_string()))
}

pub fn build_clear_cookie(is_prod: bool, name: &str) -> Result<HeaderValue, AppError> {
    build_session_cookie(is_prod, name, "", 0)
}
