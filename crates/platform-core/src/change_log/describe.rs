use axum::extract::{MatchedPath, Request};
use axum::http::Method;
use uuid::Uuid;

const MAX_NAME_LEN: usize = 100;
const READ_ENDINGS: [&str; 8] = [
    "lookup",
    "preview",
    "search",
    "recommend",
    "check",
    "resolve",
    "monthly-summary",
    "names",
];

pub(super) struct Change {
    pub(super) action: String,
    pub(super) resource: String,
    pub(super) resource_id: Option<String>,
    pub(super) path: String,
}

pub(super) fn describe(request: &Request) -> Option<Change> {
    let verb = match *request.method() {
        Method::POST => "create",
        Method::PUT | Method::PATCH => "update",
        Method::DELETE => "delete",
        _ => return None,
    };
    let pattern = request.extensions().get::<MatchedPath>()?.as_str();
    let path = request.uri().path();
    let parts: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let is_value = |part: &str| part.starts_with('{');
    let names: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !is_value(part))
        .collect();
    let last = names.last()?;
    if verb == "create"
        && (last.starts_with("by-") || last.starts_with("count-") || READ_ENDINGS.contains(last))
    {
        return None;
    }

    let acts_on_record = verb == "create"
        && parts.len() > 1
        && parts
            .get(parts.len() - 2)
            .is_some_and(|part| is_value(part));
    let mut action = names.join(".");
    if !acts_on_record {
        action.push('.');
        action.push_str(verb);
    }
    let resource = parts
        .iter()
        .take_while(|part| !is_value(part))
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    let resource_id = parts
        .iter()
        .zip(path.split('/').filter(|part| !part.is_empty()))
        .filter(|(part, _)| is_value(part))
        .find_map(|(_, value)| Uuid::parse_str(value).ok())
        .map(|id| id.to_string());
    Some(Change {
        action: action.chars().take(MAX_NAME_LEN).collect(),
        resource: resource.chars().take(MAX_NAME_LEN).collect(),
        resource_id,
        path: path.to_owned(),
    })
}
