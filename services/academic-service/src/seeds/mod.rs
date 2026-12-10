pub mod reference_data;
pub mod timetable;

pub fn check_not_production(
    app_env: Option<&str>,
    node_env: Option<&str>,
    rust_env: Option<&str>,
) -> Result<(), String> {
    for (key, value) in [
        ("APP_ENV", app_env),
        ("NODE_ENV", node_env),
        ("RUST_ENV", rust_env),
    ] {
        if let Some(raw) = value
            && raw.trim().eq_ignore_ascii_case("production")
        {
            return Err(format!(
                "refusing to run seed in production ({key}=production)"
            ));
        }
    }
    Ok(())
}

pub fn assert_not_production() -> Result<(), Box<dyn std::error::Error>> {
    let app_env = std::env::var("APP_ENV").ok();
    let node_env = std::env::var("NODE_ENV").ok();
    let rust_env = std::env::var("RUST_ENV").ok();
    check_not_production(app_env.as_deref(), node_env.as_deref(), rust_env.as_deref())
        .map_err(Into::into)
}
