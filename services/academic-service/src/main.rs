use platform_core::service::{dispatch, serve};
use sqlx::migrate::Migrator;
use std::sync::Arc;

use academic_service::app::build_router;
use academic_service::config::{AcademicConfig, DEFAULT_PORT};
use academic_service::platform::employee_lookup::HttpEmployeeLookup;
use academic_service::platform::profile_lookup::HttpProfileLookup;
use academic_service::platform::student_lookup::HttpStudentLookup;
use academic_service::seeds;
use academic_service::state::AcademicState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::config::DbConfig;
use platform_core::db::create_pool;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::middleware::build_runtime;
use platform_core::service_client::ServiceClient;
use uuid::Uuid;

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dispatch(DEFAULT_PORT, &MIGRATOR, || {
        let has_flag = |flag: &str| std::env::args().any(|arg| arg == flag);
        if has_flag("--seed-reference-data") {
            seeds::assert_not_production()?;
            let db = DbConfig::from_env()?;
            return build_runtime(1)?.block_on(run_seed_reference_data(&db));
        }
        if has_flag("--seed-timetable") {
            seeds::assert_not_production()?;
            let employee_ids = seeds::timetable::employee_ids_from_env()?;
            let db = DbConfig::from_env()?;
            return build_runtime(1)?.block_on(run_seed_timetable(&db, &employee_ids));
        }
        let cfg = AcademicConfig::from_env()?;
        build_runtime(cfg.platform.tokio_worker_threads)?.block_on(run_server(cfg))
    })
}

async fn run_seed_reference_data(db: &DbConfig) -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_pool(db).await?;
    let report = seeds::reference_data::run(&pool).await?;
    tracing::info!(
        academic_year = %report.academic_year_name,
        calendar_types_created = report.calendar_types_created,
        calendar_types_total = report.calendar_types_total,
        calendars_created = report.calendars_created,
        calendars_total = report.calendars_total,
        "academic reference data seeded"
    );
    Ok(())
}

async fn run_seed_timetable(
    db: &DbConfig,
    employee_ids: &[Uuid],
) -> Result<(), Box<dyn std::error::Error>> {
    let pool = create_pool(db).await?;
    let report = seeds::timetable::run(&pool, employee_ids).await?;
    tracing::info!(
        semester_id = %report.semester_id,
        classrooms = report.classrooms_count,
        subjects = report.subjects_count,
        assignments_created = report.assignments_created,
        assignments_reassigned = report.assignments_reassigned,
        assignments_retired = report.assignments_retired,
        assignments_total = report.assignments_total,
        schedules_created = report.schedules_created,
        capacity = report.capacity,
        "academic timetable seeded"
    );
    Ok(())
}

async fn run_server(cfg: AcademicConfig) -> Result<(), Box<dyn std::error::Error>> {
    let port = cfg.platform.port;
    let state = build_state(cfg).await?;
    serve(build_router(state), port, "academic-service").await
}

async fn build_state(cfg: AcademicConfig) -> Result<AcademicState, Box<dyn std::error::Error>> {
    let pool = create_pool(&cfg.platform.db).await?;
    let http = ServiceClient::build_http_client()?;
    let token = cfg.platform.provisioning_service_token.clone();
    let normal_client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);
    let rollover_client =
        ServiceClient::new(http.clone(), token.clone(), cfg.rollover_request_timeout);

    Ok(AcademicState {
        pool,
        tz: cfg.platform.school_time_zone.clone(),
        provisioning_token: cfg.platform.provisioning_service_token.clone(),
        rollover_request_timeout: cfg.rollover_request_timeout,
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            &cfg.platform.identity_service_url,
            token.clone(),
            cfg.upstream_timeout,
        )),
        identity: Arc::new(HttpIdentityClient::new(
            http,
            &cfg.platform.identity_service_url,
            token,
            IdentityCacheConfig::from(&cfg.platform),
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            normal_client.clone(),
            cfg.platform.identity_service_url,
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            normal_client.clone(),
            cfg.employee_service_url,
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            normal_client,
            rollover_client,
            cfg.student_service_url,
        )),
    })
}
