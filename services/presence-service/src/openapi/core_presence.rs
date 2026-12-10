use utoipa::OpenApi;

use crate::modules::credentials::domain::{
    CredentialDto, CredentialHolderDto, CredentialStatus, CredentialStatusDto,
    CredentialWithCodeDto, IssueCredentialInput, PresenceSubjectType, ReplaceCredentialInput,
    RevokeCredentialInput,
};
use crate::modules::credentials::http as cred_http;
use crate::modules::dashboard::domain::{
    AttendanceTodayDto, MyLeaveBalanceItemDto, MyPresenceDashboardDto, MyTodayPresenceDto,
    PendingLeavesDto,
};
use crate::modules::dashboard::http as dash_http;
use crate::modules::devices::domain::{
    CreateDeviceInput, DeviceDto, DeviceWithTokenDto, UpdateDeviceInput,
};
use crate::modules::devices::http as dev_http;
use crate::modules::scans::domain::{ScanDirection, ScanOutcome};
use crate::modules::scans::http::dto::{
    BatchScanResultDto, RecordBatchScansInput, RecordScanInput, ScanDeviceDto, ScanListItemDto,
    ScanPersonDto, ScanResultDto,
};
use crate::modules::scans::http::handlers as scan_http;
use crate::shared::clock::ClockAnchor;

#[derive(OpenApi)]
#[openapi(
    paths(
        dev_http::handle_list_devices,
        dev_http::handle_register_device,
        dev_http::handle_rotate_device_token,
        dev_http::handle_update_device,
        dev_http::handle_delete_device,
        cred_http::handle_list_credentials,
        cred_http::handle_print_credentials,
        cred_http::handle_get_credential,
        cred_http::handle_issue_credential,
        cred_http::handle_revoke_credential,
        cred_http::handle_replace_credential,
        scan_http::handle_pair_device,
        scan_http::handle_unpair_device,
        scan_http::handle_get_clock,
        scan_http::handle_record_scan,
        scan_http::handle_record_batch,
        scan_http::handle_list_scans,
        dash_http::handle_attendance_today,
        dash_http::handle_pending_leaves,
        dash_http::handle_my_dashboard,
    ),
    components(schemas(
        DeviceDto,
        DeviceWithTokenDto,
        CreateDeviceInput,
        UpdateDeviceInput,
        PresenceSubjectType,
        CredentialStatus,
        CredentialHolderDto,
        CredentialDto,
        CredentialWithCodeDto,
        CredentialStatusDto,
        IssueCredentialInput,
        RevokeCredentialInput,
        ReplaceCredentialInput,
        ScanOutcome,
        ScanDirection,
        RecordScanInput,
        RecordBatchScansInput,
        ScanPersonDto,
        ScanResultDto,
        BatchScanResultDto,
        ScanDeviceDto,
        ScanListItemDto,
        ClockAnchor,
        AttendanceTodayDto,
        PendingLeavesDto,
        MyTodayPresenceDto,
        MyLeaveBalanceItemDto,
        MyPresenceDashboardDto,
    ))
)]
pub(super) struct CorePresenceOpenApi;
