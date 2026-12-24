mod iam_docs;

use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::response::PaginationMeta;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::modules::accounts::domain::{
    AccountLookupResponseDto, AccountProfileResponseDto, AccountProvisionResultResponseDto,
    AccountSummaryResponseDto, AssignAccountRoleDto, ProvisionAccountAddressDto,
    ProvisionAccountDto, ProvisionAccountProfileDto, ResetPasswordEntryDto, ResetPasswordsDto,
    SetAccountActiveDto, UpdateAccountProfileDto, UserPublicResponseDto,
};
use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};
use crate::modules::auth::domain::{
    AuthIntrospectionResponseDto, AuthLoginResponseDto, AuthLoginUserResponseDto,
    AuthMeResponseDto, AuthMessageResponseDto, AuthPasswordResetRequestResponseDto,
    AuthRefreshResponseDto, AuthResultResponseDto, AuthSessionUserResponseDto, ChangePasswordDto,
    ForgotPasswordDto, IntrospectTokenDto, LoginDto, ResetPasswordDto,
};
use crate::modules::profiles::address_policy::{
    CreateAddressDto, ProfileAddressResponseDto, UpdateAddressDto,
};
use crate::modules::profiles::domain::{
    BatchProfileLookupDto, ProfileAvatarFileDto, ProfileNameResponseDto, ProfileRefItemDto,
    ProfileSummaryResponseDto, ProfileWithAvatarResponseDto, UpdateProfileDto,
};
use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, RegionNodeResponseDto, ReligionResponseDto,
};
use crate::modules::school_units::domain::{
    SchoolUnitAddressPartsDto, SchoolUnitProfileResponseDto, SchoolUnitSocialMediaItemDto,
};
use crate::modules::sso::domain::{SsoAppResponseDto, SsoExchangeDto, SsoExchangeResponseDto};

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
        components.add_security_scheme(
            "provisioning_token",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("x-provisioning-token"))),
        );
    }
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "Health",
    responses((status = 200, body = HealthResponse))
)]
#[expect(dead_code, reason = "OpenAPI path spec for shared health_router")]
fn health_spec() {}

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Identity Service API"),
    modifiers(&SecurityAddon),
    paths(
        health_spec,
        crate::modules::auth::http::auth_handlers::handle_login,
        crate::modules::auth::http::auth_handlers::handle_refresh,
        crate::modules::auth::http::auth_handlers::handle_logout,
        crate::modules::auth::http::auth_handlers::handle_get_me,
        crate::modules::auth::http::auth_handlers::handle_introspect,
        crate::modules::auth::http::password_handlers::handle_change_password,
        crate::modules::auth::http::password_handlers::handle_forgot_password,
        crate::modules::auth::http::password_handlers::handle_reset_password,
        crate::modules::auth::http::oauth_handlers::handle_google_start,
        crate::modules::auth::http::oauth_handlers::handle_google_callback,
        crate::modules::sso::http::session_handlers::handle_login,
        crate::modules::sso::http::handle_google,
        crate::modules::sso::http::handle_start,
        crate::modules::sso::http::handle_authorize,
        crate::modules::sso::http::handle_accounts,
        crate::modules::sso::http::session_handlers::handle_exchange,
        crate::modules::sso::http::handle_apps,
        crate::modules::audit_logs::http::handle_ingest,
        crate::modules::profiles::http::profile_handlers::handle_get_mine,
        crate::modules::profiles::http::profile_handlers::handle_update_mine,
        crate::modules::profiles::http::profile_handlers::handle_set_my_photo,
        crate::modules::profiles::http::profile_handlers::handle_clear_my_photo,
        crate::modules::profiles::http::address_handlers::handle_list_mine,
        crate::modules::profiles::http::address_handlers::handle_add_mine,
        crate::modules::profiles::http::address_handlers::handle_update_mine,
        crate::modules::profiles::http::address_handlers::handle_remove_mine,
        crate::modules::profiles::http::batch_handlers::handle_batch_profiles,
        crate::modules::profiles::http::batch_handlers::handle_profile_names,
        crate::modules::reference_data::http::named_handlers::handle_get_religions,
        crate::modules::reference_data::http::named_handlers::handle_get_blood_types,
        crate::modules::reference_data::http::internal_handlers::handle_get_provinces,
        crate::modules::reference_data::http::internal_handlers::handle_get_region_children,
        crate::modules::school_units::http::unit_handlers::handle_get_profile,
        crate::modules::accounts::http::handlers::handle_provision,
        crate::modules::accounts::http::handlers::handle_lookup,
        crate::modules::accounts::http::handlers::handle_lookups,
        crate::modules::accounts::http::handlers::handle_reset_passwords,
        crate::modules::accounts::http::lifecycle_handlers::handle_get_one,
        crate::modules::accounts::http::lifecycle_handlers::handle_set_active,
        crate::modules::accounts::http::lifecycle_handlers::handle_deprovision,
        crate::modules::accounts::http::lifecycle_handlers::handle_update_profile,
        crate::modules::accounts::http::lifecycle_handlers::handle_assign_role,
    ),
    components(schemas(
        ErrorEnvelope, PaginationMeta, HealthResponse, HealthInfo, HealthStatusDetail,
        LoginDto, IntrospectTokenDto, ChangePasswordDto, ForgotPasswordDto, ResetPasswordDto,
        AuthSessionUserResponseDto, AuthLoginUserResponseDto, AuthLoginResponseDto,
        AuthRefreshResponseDto, AuthIntrospectionResponseDto, AuthMeResponseDto,
        AuthMessageResponseDto, AuthResultResponseDto, AuthPasswordResetRequestResponseDto,
        SsoExchangeDto, SsoExchangeResponseDto, SsoAppResponseDto,
        IngestAuditLogDto, AuditLogEntryResponseDto,
        ProfileRefItemDto, ProfileAvatarFileDto, ProfileWithAvatarResponseDto, UpdateProfileDto,
        BatchProfileLookupDto, ProfileSummaryResponseDto, ProfileNameResponseDto,
        ProfileAddressResponseDto, CreateAddressDto, UpdateAddressDto,
        ReligionResponseDto, BloodTypeResponseDto, RegionNodeResponseDto,
        SchoolUnitAddressPartsDto, SchoolUnitSocialMediaItemDto, SchoolUnitProfileResponseDto,
        ProvisionAccountAddressDto, ProvisionAccountProfileDto, ProvisionAccountDto,
        SetAccountActiveDto, UpdateAccountProfileDto, AssignAccountRoleDto, ResetPasswordsDto,
        AccountProvisionResultResponseDto, AccountLookupResponseDto, AccountSummaryResponseDto,
        UserPublicResponseDto, AccountProfileResponseDto, ResetPasswordEntryDto,
    ))
)]
pub struct IdentityOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = IdentityOpenApi::openapi();
    doc.merge(iam_docs::iam_openapi());
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
