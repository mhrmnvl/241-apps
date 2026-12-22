use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{DefaultBodyLimit, Multipart};
use axum::http::{Request, header};
use axum::routing::post;
use platform_core::multipart::{MultipartFailure, read_single_file};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn handler(multipart: Multipart) -> String {
    match read_single_file(multipart, "file", "upload").await {
        Ok(file) => format!("ok:{}:{}", file.name, file.bytes.len()),
        Err(MultipartFailure::Missing) => "missing".to_owned(),
        Err(MultipartFailure::Duplicate) => "duplicate".to_owned(),
        Err(MultipartFailure::TooLarge) => "too-large".to_owned(),
        Err(MultipartFailure::Invalid(_)) => "invalid".to_owned(),
    }
}

fn part(name: &str, file_name: &str, data: &str) -> String {
    format!(
        "--x\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{file_name}\"\r\n\r\n{data}\r\n"
    )
}

async fn send(body: String) -> Result<String, Box<dyn std::error::Error>> {
    let app = Router::new()
        .route("/", post(handler))
        .layer(DefaultBodyLimit::max(512));
    let request = Request::post("/")
        .header(header::CONTENT_TYPE, "multipart/form-data; boundary=x")
        .body(Body::from(body))?;
    let response = app.oneshot(request).await?;
    let bytes = to_bytes(response.into_body(), 4096).await?;
    Ok(String::from_utf8(bytes.to_vec())?)
}

#[tokio::test]
async fn reads_one_file_and_names_every_failure() -> TestResult {
    let one = part("file", "a.pdf", "abc");
    let other = part("note", "n.txt", "zz");
    assert_eq!(send(format!("{other}{one}--x--\r\n")).await?, "ok:a.pdf:3");
    let blank = part("file", " ", "abc");
    assert_eq!(send(format!("{blank}--x--\r\n")).await?, "ok:upload:3");
    assert_eq!(send(format!("{other}--x--\r\n")).await?, "missing");
    assert_eq!(send(format!("{one}{one}--x--\r\n")).await?, "duplicate");
    let big = part("file", "a.pdf", &"a".repeat(600));
    assert_eq!(send(format!("{big}--x--\r\n")).await?, "too-large");
    assert_eq!(send("broken".to_owned()).await?, "invalid");
    Ok(())
}
