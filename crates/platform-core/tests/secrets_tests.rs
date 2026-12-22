use platform_core::secrets::validate_secret;

const KEY: &str = "PROVISIONING_SERVICE_TOKEN";

#[test]
fn rejects_short_secret() {
    let value = "x".repeat(31);
    let result = validate_secret(KEY, &value);
    assert!(matches!(result, Err(ref error) if {
        let message = error.to_string();
        message.contains(KEY) && !message.contains(&value)
    }));
}

#[test]
fn rejects_placeholder() {
    for prefix in ["change-me-", "CHANGEME", "your_super_secret"] {
        let value = format!("{prefix}{}", "x".repeat(40 - prefix.len()));
        assert!(validate_secret(KEY, &value).is_err(), "{prefix}");
    }
}

#[test]
fn accepts_random_hex() {
    assert!(validate_secret(KEY, &"1a2b3c4d".repeat(8)).is_ok());
}
