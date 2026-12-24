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
    SchoolUnitTypeItemResponseDto, SchoolUnitTypeSummaryDto, SocialMediaPlatformDto,
    UpdateSchoolUnitSocialMediaDto, UpdateSchoolUnitTypeDto,
};
use crate::modules::sessions::domain::AuthSessionResponseDto;
use crate::modules::users::domain::{CreateUserDto, UpdateUserDto, UserStatsResponseDto};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::modules::auth::http::native_handlers::handle_native_login,
        crate::modules::auth::http::native_handlers::handle_native_refresh,
        crate::modules::auth::http::native_handlers::handle_native_logout,
        crate::modules::users::http::handle_list_users,
        crate::modules::users::http::handle_get_users_summary,
        crate::modules::users::http::handle_create_user,
        crate::modules::users::http::handle_get_user,
        crate::modules::users::http::handle_update_user,
        crate::modules::users::http::handle_unlock_user,
        crate::modules::users::http::handle_delete_user,
        crate::modules::roles::http::handle_list_roles,
        crate::modules::roles::http::handle_create_role,
        crate::modules::roles::http::handle_get_role,
        crate::modules::roles::http::handle_update_role,
        crate::modules::roles::http::handle_delete_role,
        crate::modules::roles::http::handle_assign_role,
        crate::modules::roles::http::handle_unassign_role,
        crate::modules::permissions::http::handle_list_permissions,
        crate::modules::permissions::http::handle_create_permission,
        crate::modules::permissions::http::handle_sync_permissions,
        crate::modules::permissions::http::handle_update_permission,
        crate::modules::permissions::http::handle_delete_permission,
        crate::modules::permissions::http::handle_assign_permission_to_role,
        crate::modules::permissions::http::handle_remove_permission_from_role,
        crate::modules::sessions::http::handle_list_user_sessions,
        crate::modules::sessions::http::handle_revoke_session,
        crate::modules::sessions::http::handle_revoke_all_user_sessions,
        crate::modules::audit_logs::http::handle_list,
        crate::modules::audit_logs::http::handle_summary,
        crate::modules::profiles::http::profile_handlers::handle_get_by_user,
        crate::modules::profiles::http::profile_handlers::handle_update_by_user,
        crate::modules::profiles::http::address_handlers::handle_list_for_user,
        crate::modules::profiles::http::address_handlers::handle_add_for_user,
        crate::modules::profiles::http::address_handlers::handle_update_for_user,
        crate::modules::profiles::http::address_handlers::handle_remove_for_user,
        crate::modules::profiles::http::internal_address_handlers::handle_record_address,
        crate::modules::profiles::http::internal_address_handlers::handle_batch_addresses,
        crate::modules::reference_data::http::named_handlers::handle_create_religion,
        crate::modules::reference_data::http::named_handlers::handle_get_religion,
        crate::modules::reference_data::http::named_handlers::handle_update_religion,
        crate::modules::reference_data::http::named_handlers::handle_delete_religion,
        crate::modules::reference_data::http::internal_handlers::handle_get_active_religions,
        crate::modules::reference_data::http::internal_handlers::handle_batch_religions_by_ids,
        crate::modules::reference_data::http::named_handlers::handle_create_blood_type,
        crate::modules::reference_data::http::named_handlers::handle_get_blood_type,
        crate::modules::reference_data::http::named_handlers::handle_update_blood_type,
        crate::modules::reference_data::http::named_handlers::handle_delete_blood_type,
        crate::modules::reference_data::http::internal_handlers::handle_batch_blood_types_by_ids,
        crate::modules::reference_data::http::internal_handlers::handle_batch_regions_by_codes,
        crate::modules::school_units::http::unit_handlers::handle_get_letterhead,
        crate::modules::school_units::http::unit_handlers::handle_get_unit,
        crate::modules::school_units::http::unit_handlers::handle_create_unit,
        crate::modules::school_units::http::unit_handlers::handle_update_unit,
        crate::modules::school_units::http::address_social_handlers::handle_get_address,
        crate::modules::school_units::http::address_social_handlers::handle_create_address,
        crate::modules::school_units::http::address_social_handlers::handle_update_address,
        crate::modules::school_units::http::address_social_handlers::handle_delete_address,
        crate::modules::school_units::http::address_social_handlers::handle_list_socials,
        crate::modules::school_units::http::address_social_handlers::handle_create_social,
        crate::modules::school_units::http::address_social_handlers::handle_update_social,
        crate::modules::school_units::http::address_social_handlers::handle_delete_social,
        crate::modules::school_units::http::type_handlers::handle_list_types,
        crate::modules::school_units::http::type_handlers::handle_create_type,
        crate::modules::school_units::http::type_handlers::handle_get_type,
        crate::modules::school_units::http::type_handlers::handle_update_type,
        crate::modules::school_units::http::type_handlers::handle_delete_type,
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
    ))
)]
struct IamOpenApi;

pub(super) fn iam_openapi() -> utoipa::openapi::OpenApi {
    IamOpenApi::openapi()
}
