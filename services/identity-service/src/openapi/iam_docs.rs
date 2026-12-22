use utoipa::OpenApi;

use crate::modules::audit_logs::domain::AuditLogStatsResponseDto;
use crate::modules::auth::native_domain::{
    NativeAuthResponseDto, NativeLoginDto, NativeLogoutDto, NativeRefreshDto, NativeUserDto,
};
use crate::modules::permissions::domain::{
    AssignPermissionDto, CreatePermissionDto, PermissionCatalogItemResponseDto,
    PermissionItemResponseDto, PermissionSyncResponseDto, UpdatePermissionDto,
};
use crate::modules::profiles::http::internal_address_handlers::{
    AddressesForUserDto, BatchAddressLookupDto, RecordAddressDto,
};
use crate::modules::reference_data::domain::{
    BatchIdsDto, CreateBloodTypeDto, CreateReligionDto, RegionCodesDto, UpdateBloodTypeDto,
    UpdateReligionDto,
};
use crate::modules::roles::domain::{
    AssignRoleDto, CreateRoleDto, RolePermissionResponseDto, RoleWithPermissionsResponseDto,
    UpdateRoleDto,
};
use crate::modules::school_units::domain::{
    CreateSchoolUnitDto, SchoolUnitDetailResponseDto, SchoolUnitLetterheadResponseDto,
    UpdateSchoolUnitDto,
};
use crate::modules::school_units::sub_domain::{
    CreateSchoolUnitSocialMediaDto, CreateSchoolUnitTypeDto, SchoolUnitAddressResponseDto,
    SchoolUnitSocialMediaDetailDto, SchoolUnitSocialMediaItemResponseDto,
    SchoolUnitTypeDeletedResponseDto, SchoolUnitTypeItemResponseDto, SchoolUnitTypeSummaryDto,
    SocialMediaPlatformDto, UpdateSchoolUnitSocialMediaDto, UpdateSchoolUnitTypeDto,
};
use crate::modules::sessions::domain::AuthSessionResponseDto;
use crate::modules::users::domain::{CreateUserDto, UpdateUserDto, UserStatsResponseDto};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::modules::auth::http::native_handlers::native_login,
        crate::modules::auth::http::native_handlers::native_refresh,
        crate::modules::auth::http::native_handlers::native_logout,
        crate::modules::users::http::list_users,
        crate::modules::users::http::get_users_summary,
        crate::modules::users::http::create_user,
        crate::modules::users::http::get_user,
        crate::modules::users::http::update_user,
        crate::modules::users::http::unlock_user,
        crate::modules::users::http::delete_user,
        crate::modules::roles::http::list_roles,
        crate::modules::roles::http::create_role,
        crate::modules::roles::http::get_role,
        crate::modules::roles::http::update_role,
        crate::modules::roles::http::delete_role,
        crate::modules::roles::http::assign_role,
        crate::modules::roles::http::unassign_role,
        crate::modules::permissions::http::list_permissions,
        crate::modules::permissions::http::create_permission,
        crate::modules::permissions::http::sync_permissions,
        crate::modules::permissions::http::update_permission,
        crate::modules::permissions::http::delete_permission,
        crate::modules::permissions::http::assign_permission_to_role,
        crate::modules::permissions::http::remove_permission_from_role,
        crate::modules::sessions::http::list_user_sessions,
        crate::modules::sessions::http::revoke_session,
        crate::modules::sessions::http::revoke_all_user_sessions,
        crate::modules::audit_logs::http::list,
        crate::modules::audit_logs::http::summary,
        crate::modules::profiles::http::profile_handlers::get_by_user,
        crate::modules::profiles::http::profile_handlers::update_by_user,
        crate::modules::profiles::http::address_handlers::list_for_user,
        crate::modules::profiles::http::address_handlers::add_for_user,
        crate::modules::profiles::http::address_handlers::update_for_user,
        crate::modules::profiles::http::address_handlers::remove_for_user,
        crate::modules::profiles::http::internal_address_handlers::list_by_role,
        crate::modules::profiles::http::internal_address_handlers::record_address,
        crate::modules::profiles::http::internal_address_handlers::batch_addresses,
        crate::modules::reference_data::http::named_handlers::create_religion,
        crate::modules::reference_data::http::named_handlers::get_religion,
        crate::modules::reference_data::http::named_handlers::update_religion,
        crate::modules::reference_data::http::named_handlers::delete_religion,
        crate::modules::reference_data::http::internal_handlers::get_active_religions,
        crate::modules::reference_data::http::internal_handlers::batch_religions_by_ids,
        crate::modules::reference_data::http::named_handlers::create_blood_type,
        crate::modules::reference_data::http::named_handlers::get_blood_type,
        crate::modules::reference_data::http::named_handlers::update_blood_type,
        crate::modules::reference_data::http::named_handlers::delete_blood_type,
        crate::modules::reference_data::http::internal_handlers::batch_blood_types_by_ids,
        crate::modules::reference_data::http::internal_handlers::batch_regions_by_codes,
        crate::modules::school_units::http::unit_handlers::get_letterhead,
        crate::modules::school_units::http::unit_handlers::get_unit,
        crate::modules::school_units::http::unit_handlers::create_unit,
        crate::modules::school_units::http::unit_handlers::update_unit,
        crate::modules::school_units::http::address_social_handlers::get_address,
        crate::modules::school_units::http::address_social_handlers::create_address,
        crate::modules::school_units::http::address_social_handlers::update_address,
        crate::modules::school_units::http::address_social_handlers::delete_address,
        crate::modules::school_units::http::address_social_handlers::list_socials,
        crate::modules::school_units::http::address_social_handlers::create_social,
        crate::modules::school_units::http::address_social_handlers::update_social,
        crate::modules::school_units::http::address_social_handlers::delete_social,
        crate::modules::school_units::http::type_handlers::list_types,
        crate::modules::school_units::http::type_handlers::create_type,
        crate::modules::school_units::http::type_handlers::get_type,
        crate::modules::school_units::http::type_handlers::update_type,
        crate::modules::school_units::http::type_handlers::delete_type,
    ),
    components(schemas(
        NativeLoginDto,
        NativeRefreshDto,
        NativeLogoutDto,
        NativeUserDto,
        NativeAuthResponseDto,
        CreateUserDto,
        UpdateUserDto,
        UserStatsResponseDto,
        RolePermissionResponseDto,
        RoleWithPermissionsResponseDto,
        CreateRoleDto,
        UpdateRoleDto,
        AssignRoleDto,
        PermissionItemResponseDto,
        PermissionCatalogItemResponseDto,
        PermissionSyncResponseDto,
        CreatePermissionDto,
        UpdatePermissionDto,
        AssignPermissionDto,
        AuthSessionResponseDto,
        AuditLogStatsResponseDto,
        RecordAddressDto,
        BatchAddressLookupDto,
        AddressesForUserDto,
        CreateReligionDto,
        UpdateReligionDto,
        CreateBloodTypeDto,
        UpdateBloodTypeDto,
        BatchIdsDto,
        RegionCodesDto,
        CreateSchoolUnitDto,
        UpdateSchoolUnitDto,
        SchoolUnitDetailResponseDto,
        SchoolUnitLetterheadResponseDto,
        SchoolUnitTypeSummaryDto,
        SchoolUnitAddressResponseDto,
        SocialMediaPlatformDto,
        SchoolUnitSocialMediaDetailDto,
        SchoolUnitSocialMediaItemResponseDto,
        CreateSchoolUnitSocialMediaDto,
        UpdateSchoolUnitSocialMediaDto,
        SchoolUnitTypeItemResponseDto,
        CreateSchoolUnitTypeDto,
        UpdateSchoolUnitTypeDto,
        SchoolUnitTypeDeletedResponseDto,
    ))
)]
struct IamOpenApi;

pub fn iam_openapi() -> utoipa::openapi::OpenApi {
    IamOpenApi::openapi()
}
