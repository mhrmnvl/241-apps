mod iam_docs;

use service_kit::openapi::document;
use utoipa::OpenApi;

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
    SchoolUnitAddressPartsDto, SchoolUnitProfileResponseDto,
};
use crate::modules::school_units::sub_domain::SchoolUnitSocialMediaDto;
use crate::modules::sso::domain::{SsoAppResponseDto, SsoExchangeDto, SsoExchangeResponseDto};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Identity Service API"),
    paths(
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
        crate::modules::accounts::http::lifecycle_handlers::handle_take_back,
        crate::modules::accounts::http::lifecycle_handlers::handle_update_profile,
        crate::modules::accounts::http::lifecycle_handlers::handle_assign_role,
    ),
    components(schemas(
        LoginDto,
        IntrospectTokenDto,
        ChangePasswordDto,
        ForgotPasswordDto,
        ResetPasswordDto,
        AuthSessionUserResponseDto,
        AuthLoginUserResponseDto,
        AuthLoginResponseDto,
        AuthRefreshResponseDto,
        AuthIntrospectionResponseDto,
        AuthMeResponseDto,
        AuthMessageResponseDto,
        AuthResultResponseDto,
        AuthPasswordResetRequestResponseDto,
        SsoExchangeDto,
        SsoExchangeResponseDto,
        SsoAppResponseDto,
        IngestAuditLogDto,
        AuditLogEntryResponseDto,
        ProfileRefItemDto,
        ProfileAvatarFileDto,
        ProfileWithAvatarResponseDto,
        UpdateProfileDto,
        BatchProfileLookupDto,
        ProfileSummaryResponseDto,
        ProfileNameResponseDto,
        ProfileAddressResponseDto,
        CreateAddressDto,
        UpdateAddressDto,
        ReligionResponseDto,
        BloodTypeResponseDto,
        RegionNodeResponseDto,
        SchoolUnitAddressPartsDto,
        SchoolUnitSocialMediaDto,
        SchoolUnitProfileResponseDto,
        ProvisionAccountAddressDto,
        ProvisionAccountProfileDto,
        ProvisionAccountDto,
        SetAccountActiveDto,
        UpdateAccountProfileDto,
        AssignAccountRoleDto,
        ResetPasswordsDto,
        AccountProvisionResultResponseDto,
        AccountLookupResponseDto,
        AccountSummaryResponseDto,
        UserPublicResponseDto,
        AccountProfileResponseDto,
        ResetPasswordEntryDto,
    ))
)]
pub struct IdentityOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = IdentityOpenApi::openapi();
    doc.merge(iam_docs::iam_openapi());
    document(doc, env!("CARGO_PKG_VERSION"))
}
