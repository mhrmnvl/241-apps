mod example;

use std::path::Path;
use std::sync::{Arc, Mutex};

use platform_core::service_client::ServiceClient;
use serde::Serialize;
use serde_json::Value;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use example::{example, input_problems, resolve};

pub(crate) type TestError = Box<dyn std::error::Error>;
pub(crate) type TestResult = Result<(), TestError>;

pub(crate) fn read_contract(provider: &str) -> Result<Value, TestError> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(provider)
        .join("openapi.json");
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

struct Answers {
    contract: Value,
    problems: Arc<Mutex<Vec<String>>>,
}

pub(crate) struct Provider {
    server: MockServer,
    problems: Arc<Mutex<Vec<String>>>,
}

fn matches_path(template: &str, path: &str) -> bool {
    let (template, path): (Vec<&str>, Vec<&str>) =
        (template.split('/').collect(), path.split('/').collect());
    template.len() == path.len()
        && template
            .iter()
            .zip(&path)
            .all(|(wanted, given)| wanted.starts_with('{') || wanted == given)
}

impl Answers {
    fn operation(&self, request: &Request) -> Option<&Value> {
        let method = request.method.as_str().to_lowercase();
        let path = request.url.path();
        let paths = self.contract["paths"].as_object()?;
        let exact = paths.get(path).and_then(|found| found.get(&method));
        exact.or_else(|| {
            paths
                .iter()
                .filter(|(template, _)| matches_path(template, path))
                .find_map(|(_, found)| found.get(&method))
        })
    }

    fn query_problems(operation: &Value, request: &Request) -> Vec<String> {
        let parameters: Vec<&Value> = operation["parameters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|parameter| parameter["in"] == "query")
            .collect();
        let sent: Vec<String> = request
            .url
            .query_pairs()
            .map(|(name, _)| name.into_owned())
            .collect();
        let unknown = sent
            .iter()
            .filter(|name| !parameters.iter().any(|known| known["name"] == **name))
            .map(|name| format!("unknown query {name}"));
        let missing = parameters
            .iter()
            .filter(|known| known["required"] == true)
            .filter_map(|known| known["name"].as_str())
            .filter(|name| !sent.iter().any(|given| given == name))
            .map(|name| format!("missing query {name}"));
        unknown.chain(missing).collect()
    }
}

impl Respond for Answers {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let label = format!("{} {}", request.method, request.url.path());
        let mut problems = Vec::new();
        let mut answer = ResponseTemplate::new(500);
        if let Some(operation) = self.operation(request) {
            problems.extend(Self::query_problems(operation, request));
            let body = &operation["requestBody"]["content"]["application/json"]["schema"];
            if !body.is_null() {
                let sent = serde_json::from_slice(&request.body).unwrap_or_default();
                problems.extend(input_problems(&self.contract, body, &sent));
            }
            let responses = &operation["responses"];
            for status in [200, 201, 204] {
                let found = &responses[status.to_string()];
                if found.is_null() {
                    continue;
                }
                let schema = &found["content"]["application/json"]["schema"];
                answer = ResponseTemplate::new(status);
                if !schema.is_null() {
                    let schema = resolve(&self.contract, schema);
                    answer = answer.set_body_json(example(&self.contract, schema, 0, 0));
                }
                break;
            }
        } else {
            problems.push("no such endpoint".to_owned());
        }
        if let Ok(mut all) = self.problems.lock() {
            all.extend(problems.iter().map(|problem| format!("{label}: {problem}")));
        }
        answer
    }
}

impl Provider {
    pub(crate) async fn start(contract: Value) -> Self {
        let server = MockServer::start().await;
        let problems = Arc::new(Mutex::new(Vec::new()));
        Mock::given(any())
            .respond_with(Answers {
                contract,
                problems: Arc::clone(&problems),
            })
            .mount(&server)
            .await;
        Self { server, problems }
    }

    pub(crate) fn url(&self) -> String {
        self.server.uri()
    }

    pub(crate) fn client() -> Result<ServiceClient, TestError> {
        Ok(ServiceClient::new(
            ServiceClient::build_http_client()?,
            "token".to_owned(),
            service_clients::READ_TIMEOUT,
        ))
    }

    pub(crate) fn check<T: Serialize, E: std::fmt::Debug>(
        &self,
        call: &str,
        answer: &Result<T, E>,
    ) {
        let mut found = Vec::new();
        match answer {
            Ok(answer) => match serde_json::to_value(answer) {
                Ok(value) => empty_places(&value, call, &mut found),
                Err(err) => found.push(format!("{call}: {err}")),
            },
            Err(err) => found.push(format!("{call}: {err:?}")),
        }
        if let Ok(mut all) = self.problems.lock() {
            all.extend(found);
        }
    }

    pub(crate) fn problems(&self) -> Vec<String> {
        self.problems.lock().map_or_default(|found| found.clone())
    }
}

fn empty_places(value: &Value, place: &str, found: &mut Vec<String>) {
    let empty = match value {
        Value::Null | Value::Bool(false) => true,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(text) => text.is_empty(),
        Value::Array(rows) => {
            for row in rows {
                empty_places(row, place, found);
            }
            rows.is_empty()
        }
        Value::Object(fields) => {
            for (name, field) in fields {
                empty_places(field, &format!("{place}.{name}"), found);
            }
            false
        }
        Value::Bool(true) => false,
    };
    if empty {
        found.push(format!("{place}: not filled by the contract"));
    }
}
