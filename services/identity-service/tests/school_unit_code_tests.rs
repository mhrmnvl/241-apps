use identity_service::modules::school_units::use_cases::{
    get_letterhead, manage_address, manage_social_media, manage_unit,
};
use platform_core::error::AppError;
use sqlx::PgPool;

fn assert_not_set_up<T>(result: Result<T, AppError>) {
    assert!(matches!(
        result,
        Err(AppError::NotFound { code: Some(code), .. }) if code == "SCHOOL_UNIT_NOT_SET_UP"
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn a_missing_school_profile_is_answered_with_a_code(pool: PgPool) {
    assert_not_set_up(manage_unit::get(&pool).await);
    assert_not_set_up(get_letterhead::execute(&pool).await);
    assert_not_set_up(manage_address::get(&pool).await);
    assert_not_set_up(manage_social_media::list(&pool).await);
}
