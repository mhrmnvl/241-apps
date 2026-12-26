use identity_service::modules::school_units::domain::CreateSchoolUnitDto;
use identity_service::modules::school_units::sub_domain::SocialMediaChoiceDto;
use identity_service::modules::school_units::use_cases::{
    get_letterhead, manage_address, manage_social_media, manage_unit,
};
use serde_json::{Value, json};
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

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

async fn save_links(pool: &PgPool, links: Value) -> Result<Vec<SocialMediaChoiceDto>, AppError> {
    let request = serde_json::from_value(json!({ "socialMedias": links }))
        .map_err(|_| AppError::bad_request("TEST_REQUEST"))?;
    manage_social_media::replace(pool, &request).await
}

fn usernames(choices: &[SocialMediaChoiceDto]) -> Vec<(&str, Option<&str>)> {
    choices
        .iter()
        .map(|choice| (choice.name.as_str(), choice.username.as_deref()))
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn saving_the_social_medias_replaces_all_of_them(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    manage_unit::create(&pool, school("20212345", "info@contoh.sch.id")?).await?;
    let choices = manage_social_media::list(&pool).await?;
    let none = [
        ("Facebook", None),
        ("Instagram", None),
        ("TikTok", None),
        ("YouTube", None),
    ];
    assert_eq!(usernames(&choices), none);
    let [_, instagram, tiktok, youtube] = &choices[..] else {
        return Err("four platforms".into());
    };

    let saved = save_links(
        &pool,
        json!([
            { "socialMediaId": instagram.social_media_id, "username": " @mts241.official " },
            { "socialMediaId": tiktok.social_media_id, "username": "  " },
            { "socialMediaId": youtube.social_media_id, "username": "mts_241-al" },
        ]),
    )
    .await?;
    assert_eq!(
        usernames(&saved),
        [
            ("Facebook", None),
            ("Instagram", Some("mts241.official")),
            ("TikTok", None),
            ("YouTube", Some("mts_241-al")),
        ]
    );

    let saved = save_links(
        &pool,
        json!([{ "socialMediaId": youtube.social_media_id, "username": "mts241" }]),
    )
    .await?;
    assert_eq!(usernames(&saved)[1], ("Instagram", None));
    assert_eq!(usernames(&saved)[3], ("YouTube", Some("mts241")));

    assert_eq!(usernames(&save_links(&pool, json!([])).await?), none);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_refused_social_media_leaves_the_saved_ones(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    manage_unit::create(&pool, school("20212345", "info@contoh.sch.id")?).await?;
    let id = manage_social_media::list(&pool).await?[0].social_media_id;
    let one = |username: &str| json!({ "socialMediaId": id, "username": username });
    let longest = "a".repeat(100);
    save_links(&pool, json!([one(&longest)])).await?;

    for (links, code) in [
        (
            json!([one("https://www.facebook.com/mts241")]),
            "SOCIAL_MEDIA_USERNAME_INVALID",
        ),
        (json!([one("mts 241")]), "SOCIAL_MEDIA_USERNAME_INVALID"),
        (
            json!([one(&format!("{longest}a"))]),
            "SOCIAL_MEDIA_USERNAME_INVALID",
        ),
        (json!([one("one"), one("two")]), "SOCIAL_MEDIA_REPEATED"),
        (
            json!([{ "socialMediaId": Uuid::new_v4(), "username": "mts241" }]),
            "SOCIAL_MEDIA_PLATFORM_NOT_FOUND",
        ),
    ] {
        let refused = save_links(&pool, links).await;
        assert!(
            matches!(
                &refused,
                Err(AppError::BadRequest(refusal) | AppError::NotFound(refusal))
                    if refusal.code == code
            ),
            "{refused:?}"
        );
    }
    let kept = manage_social_media::list(&pool).await?;
    assert_eq!(kept[0].username, Some(longest));
    Ok(())
}
