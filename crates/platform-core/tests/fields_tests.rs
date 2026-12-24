use axum::response::IntoResponse;
use http::StatusCode;
use platform_core::fields::{
    FieldError, optional, parse_changed, parse_email, parse_nik, parse_nisn, parse_npsn,
    parse_patch, parse_phone, parse_postal_code,
};
use platform_core::patch::PatchField;
use serde::Deserialize;

#[derive(Deserialize)]
struct Example {
    field: String,
    input: String,
    ok: bool,
    value: Option<String>,
}

fn parse(field: &str, input: &str) -> Option<Result<String, FieldError>> {
    Some(match field {
        "nik" => parse_nik(input),
        "nisn" => parse_nisn(input),
        "npsn" => parse_npsn(input),
        "postalCode" => parse_postal_code(input),
        "phone" => parse_phone(input),
        "email" => parse_email(input),
        _ => return None,
    })
}

#[test]
fn the_shared_examples_hold() -> Result<(), serde_json::Error> {
    let examples: Vec<Example> =
        serde_json::from_str(include_str!("../../../docs/standards/field-rules.json"))?;
    assert!(examples.len() > 40);
    for example in examples {
        let name = format!("{} {:?}", example.field, example.input);
        let parsed = parse(&example.field, &example.input).map(Result::ok);
        assert_eq!(example.ok, example.value.is_some(), "{name}");
        assert_eq!(parsed, Some(example.value), "{name}");
    }
    Ok(())
}

#[test]
fn an_unchanged_old_value_stays_and_a_new_one_must_be_valid() {
    let old_phone = Some("022-5940123");
    assert_eq!(
        parse_changed("ABC", Some("ABC"), parse_nik).as_deref(),
        Ok("ABC")
    );
    assert_eq!(
        parse_changed(" 022-5940123 ", old_phone, parse_phone).as_deref(),
        Ok("022-5940123")
    );
    assert!(parse_changed("ABD", Some("ABC"), parse_nik).is_err());
    assert!(parse_changed("ABC", None, parse_nik).is_err());
    assert_eq!(
        parse_changed("+6281234567890", old_phone, parse_phone).as_deref(),
        Ok("081234567890")
    );
}

#[test]
fn a_blank_optional_value_is_none() {
    assert_eq!(optional(None, parse_email), Ok(None));
    assert_eq!(optional(Some("  "), parse_email), Ok(None));
    assert_eq!(
        optional(Some("A@Contoh.id"), parse_email),
        Ok(Some("a@contoh.id".to_owned()))
    );
    assert!(optional(Some("a@"), parse_email).is_err());
}

#[test]
fn a_patch_keeps_its_three_states() {
    let set = |raw: &str| PatchField::Set(raw.to_owned());
    let patch = |field| parse_patch(field, Some("022-5940123"), parse_phone);
    assert_eq!(patch(PatchField::Unchanged), Ok(PatchField::Unchanged));
    assert_eq!(patch(set(" ")), Ok(PatchField::Clear));
    assert_eq!(patch(set("022-5940123")), Ok(set("022-5940123")));
    assert_eq!(patch(set("+6281234567890")), Ok(set("081234567890")));
    assert!(patch(set("123")).is_err());
}

#[test]
fn a_refusal_names_the_rule_and_the_field() -> Result<(), Box<dyn std::error::Error>> {
    let error = parse_nik("ABC")
        .err()
        .ok_or("three letters are not a NIK")?;
    let body = serde_json::to_value(error.at("parentNik").into_refusal())?;
    assert_eq!(body["code"], "NIK_INVALID");
    assert_eq!(body["data"]["field"], "parentNik");
    assert_eq!(
        error.at("nik").into_response().status(),
        StatusCode::BAD_REQUEST
    );
    Ok(())
}
