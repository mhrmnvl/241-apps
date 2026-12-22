use std::sync::atomic::{AtomicBool, Ordering};

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use platform_core::config::{DbConfig, EnvReader, PlatformConfig};
use platform_core::service::{dispatch_with, migrate, run_healthcheck, serve_with_jobs};
use sqlx::migrate::Migrator;
use tokio::net::TcpListener;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn health_port(status: StatusCode) -> Result<u16, std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let app = Router::new().route("/health", get(move || async move { status }));
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(port)
}

#[tokio::test]
async fn healthcheck_fails_on_503_and_closed_port() -> TestResult {
    run_healthcheck(health_port(StatusCode::OK).await?).await?;
    let down = health_port(StatusCode::SERVICE_UNAVAILABLE).await?;
    assert!(run_healthcheck(down).await.is_err());
    let closed = TcpListener::bind("127.0.0.1:0").await?.local_addr()?.port();
    assert!(run_healthcheck(closed).await.is_err());
    Ok(())
}

#[tokio::test]
async fn a_taken_port_stops_the_service_before_any_job_starts() -> TestResult {
    let taken = TcpListener::bind("0.0.0.0:0").await?;
    let port = taken.local_addr()?.port();
    let started = AtomicBool::new(false);
    let outcome = serve_with_jobs(Router::new(), port, "svc", |_shutdown| {
        started.store(true, Ordering::SeqCst);
        Vec::new()
    })
    .await;
    assert!(outcome.is_err());
    assert!(!started.load(Ordering::SeqCst));
    Ok(())
}

#[test]
fn migrate_flag_never_starts_the_server() {
    let served = AtomicBool::new(false);
    let serve = || {
        served.store(true, Ordering::SeqCst);
        Ok(())
    };
    let args = ["svc".to_owned(), "--migrate".to_owned()];
    let env = EnvReader::new(|_| None);
    let migrator = Migrator::DEFAULT;
    let outcome = dispatch_with(&args, &env, 1, &migrator, serve);
    assert!(outcome.is_err_and(|err| err.to_string().contains("DATABASE_URL")));
    assert!(!served.load(Ordering::SeqCst));
}

#[sqlx::test(migrations = false)]
async fn migrate_runs_the_migrator(pool: sqlx::PgPool) -> TestResult {
    let dir = std::env::temp_dir().join(format!("migrator-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("1_probe.sql"), "CREATE TABLE probe (id int);")?;
    let migrator = Migrator::new(dir.as_path()).await?;
    let database = pool
        .connect_options()
        .get_database()
        .unwrap_or_default()
        .to_owned();
    let base = std::env::var("DATABASE_URL")?;
    let (server, _) = base
        .rsplit_once('/')
        .ok_or("DATABASE_URL without database")?;
    let db = DbConfig::from_reader(&EnvReader::new(|key| {
        (key == "DATABASE_URL").then(|| format!("{server}/{database}"))
    }))?;
    migrate(&db, &migrator).await?;
    sqlx::query("SELECT id FROM probe").fetch_all(&pool).await?;
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

#[test]
fn blank_values_count_as_missing_and_bad_numbers_hide_the_value() {
    let env = EnvReader::new(|key| match key {
        "DATABASE_URL" => Some("   ".to_owned()),
        "PORT" => Some("s3cret".to_owned()),
        _ => None,
    });
    let missing = DbConfig::from_reader(&env)
        .map(|_| ())
        .map_err(|err| err.to_string());
    assert_eq!(
        missing,
        Err("missing required environment variable: DATABASE_URL".to_owned())
    );
    let invalid = PlatformConfig::from_reader(&env, 1)
        .map(|_| ())
        .map_err(|err| err.to_string());
    assert!(invalid.is_err_and(|text| text.contains("PORT") && !text.contains("s3cret")));
}
