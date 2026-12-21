use platform_core::error::AppError;
use platform_core::password_policy::{PasswordRuleError as Rule, check_password};

#[test]
fn counts_normalized_characters_without_trimming() {
    for short in ["a".repeat(11), "é".repeat(11), "e\u{301}".repeat(11)] {
        assert_eq!(check_password(&short, None), Err(Rule::TooShort));
    }
    for valid in [
        "            ",
        "  kuda lari ",
        "kuda lari di sawah",
        &"🐎".repeat(128),
    ] {
        assert_eq!(check_password(valid, None), Ok(()));
    }
    assert_eq!(check_password(&"x".repeat(129), None), Err(Rule::TooLong));
}

#[test]
fn checks_whole_common_passwords_and_context_case_insensitively() {
    for common in ["PASSWORD1234", "password1234", "123456789012"] {
        assert_eq!(check_password(common, None), Err(Rule::TooCommon));
    }
    assert!(check_password(" password1234 ", None).is_ok());
    assert_eq!(
        check_password("xxBudi.Santoso99", Some("budi.santoso")),
        Err(Rule::ContainsUsername)
    );
    assert!(check_password("xxBudi.Santoso99", Some("bu")).is_ok());
    for name in ["Al-Ikhlash", "persis241", "mts241", "alikhlash"] {
        let input = format!("kelas7{name}ok");
        assert_eq!(check_password(&input, None), Err(Rule::ContainsSchoolName));
    }
}

#[test]
fn carries_policy_codes_and_messages_into_bad_requests() {
    for (rule, code) in [
        (Rule::TooShort, "PASSWORD_TOO_SHORT"),
        (Rule::TooLong, "PASSWORD_TOO_LONG"),
        (Rule::TooCommon, "PASSWORD_TOO_COMMON"),
        (Rule::ContainsUsername, "PASSWORD_CONTAINS_USERNAME"),
        (Rule::ContainsSchoolName, "PASSWORD_CONTAINS_SCHOOL_NAME"),
    ] {
        assert!(
            matches!(AppError::from(rule), AppError::BadRequest { code: Some(actual), message } if actual == code && !message.is_empty())
        );
    }
}
