use wiremock::matchers::{body_string_contains, header, header_regex, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) const PASSWORD: &str = "rahasia-guru-123";
pub(crate) const IXA: &str = "YWphci1peGE+/w==:a2V5";
pub(crate) const IXA_ENC: &str = "YWphci1peGE%2B%2Fw%3D%3D%3Aa2V5";

pub(crate) fn fixture(name: &str) -> String {
    let dir = format!(
        "{}/tests/fixtures/rdm-http/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&dir).unwrap_or_default()
}

pub(crate) fn json_ok(body: String) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.into_bytes(), "application/json")
}

pub(crate) async fn mount_login(server: &MockServer, login_body: String) {
    Mock::given(method("GET"))
        .and(path("/"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("login-page.html").into_bytes(), "text/html")
                .insert_header("set-cookie", "_revision=20261212; path=/"),
        )
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/login/dologin"))
        .and(header("x-requested-with", "XMLHttpRequest"))
        .and(header_regex("cookie", "_revision=20261212"))
        .and(body_string_contains("csrf_token=csrf-token-1"))
        .and(body_string_contains("tahunajaran=ta-2026"))
        .and(body_string_contains("semester=sem-1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(login_body.into_bytes(), "application/json")
                .insert_header(
                    "set-cookie",
                    "rdmData=session-abc; Max-Age=86400; path=/; secure; HttpOnly",
                ),
        )
        .mount(server)
        .await;
}

pub(crate) async fn mount_class_routes(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/guru/getkelas"))
        .and(header_regex("cookie", "rdmData=session-abc"))
        .respond_with(json_ok(fixture("teacher-classes.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/datasiswa/{IXA_ENC}")))
        .and(header_regex("cookie", &format!("selectkelas={IXA_ENC}")))
        .respond_with(json_ok(fixture("class-students.json")))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/guru/kelas/bobot/{IXA_ENC}")))
        .and(header_regex("cookie", &format!("selectkelas={IXA_ENC}")))
        .respond_with(json_ok(fixture("class-weights.json")))
        .mount(server)
        .await;
}
