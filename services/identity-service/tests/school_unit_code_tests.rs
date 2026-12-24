use identity_service::modules::school_units::domain::CreateSchoolUnitDto;
use identity_service::modules::school_units::use_cases::{
    get_letterhead, manage_address, manage_social_media, manage_unit,
};
use platform_core::error::AppError;
use serde_json::json;
use sqlx::PgPool;

fn assert_not_set_up<T>(result: Result<T, AppError>) {
    assert!(matches!(
        result,
        Err(AppError::NotFound(refusal)) if refusal.code == "SCHOOL_UNIT_NOT_SET_UP"
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_missing_school_profile_is_answered_with_a_code(pool: PgPool) {
    assert_not_set_up(manage_unit::get(&pool).await);
    assert_not_set_up(get_letterhead::execute(&pool).await);
    assert_not_set_up(manage_address::get(&pool).await);
    assert_not_set_up(manage_social_media::list(&pool).await);
}

fn school(npsn: &str, email: &str) -> Result<CreateSchoolUnitDto, serde_json::Error> {
    serde_json::from_value(json!({
        "name": "MTs Contoh", "surname": "Contoh", "nsm": "121232040001", "npsn": npsn,
        "status": "PRIVATE", "npwp": "00.000.000.0-000.000", "phone": "(022) 1234567",
        "email": email, "website": "https://contoh.sch.id"
    }))
}

#[sqlx::test(migrations = "./migrations")]
async fn a_school_keeps_a_landline_but_needs_a_valid_npsn_and_email(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    for (npsn, email, code) in [
        ("123", "info@contoh.sch.id", "NPSN_INVALID"),
        ("20212345", "info", "EMAIL_INVALID"),
    ] {
        let refused = manage_unit::create(&pool, school(npsn, email)?).await;
        assert!(
            matches!(&refused, Err(AppError::BadRequest(refusal)) if refusal.code == code),
            "{refused:?}"
        );
    }
    let saved = manage_unit::create(&pool, school("20212345", "Info@Contoh.sch.id")?).await?;
    assert_eq!(saved.phone, "(022) 1234567");
    assert_eq!(saved.email, "info@contoh.sch.id");
    Ok(())
}
