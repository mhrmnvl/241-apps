use utoipa::OpenApi;

use crate::modules::attendance_periods::domain::{
    AttendancePeriodDto, AttendancePeriodStatus, PeriodClosedDto,
};
use crate::modules::attendance_periods::http as period_http;
use crate::modules::daily_records::domain::{
    CorrectableField, DailyPresenceDto, MonthlyPresenceSummaryDto, PresenceDayStatus,
    PresenceRecapDto, PresenceRecapExportRowDto, PresenceRecapRowDto, PresenceValueSource,
    RecapPeriodDto,
};
use crate::modules::daily_records::http::dto::{
    CreateDailyPresenceInput, DailyPresenceDetailDto, DailyPresenceHolderDto,
    DailyPresenceListItemDto, MyDailyPresenceDto, PresenceActorDto, PresenceCorrectionDto,
    UpdateDailyPresenceInput,
};
use crate::modules::daily_records::http::handlers as dr_http;
use crate::modules::daily_records::http::internal::{
    self as dr_internal, ByUsersDailyPresencesInput, GateSuggestionDto, MonthlySummaryInput,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        dr_http::handle_list_daily_records,
        dr_http::handle_get_my_daily_records,
        dr_http::handle_get_recap,
        dr_http::handle_export_recap,
        dr_http::handle_get_daily_record,
        dr_http::handle_create_daily_record,
        dr_http::handle_update_daily_record,
        dr_internal::handle_by_users,
        dr_internal::handle_monthly_summary,
        period_http::handle_list_periods,
        period_http::handle_close_period,
        period_http::handle_is_period_closed,
    ),
    components(schemas(
        PresenceDayStatus,
        PresenceValueSource,
        CorrectableField,
        DailyPresenceDto,
        MonthlyPresenceSummaryDto,
        RecapPeriodDto,
        PresenceRecapRowDto,
        PresenceRecapDto,
        PresenceRecapExportRowDto,
        DailyPresenceHolderDto,
        DailyPresenceListItemDto,
        PresenceActorDto,
        PresenceCorrectionDto,
        DailyPresenceDetailDto,
        MyDailyPresenceDto,
        CreateDailyPresenceInput,
        UpdateDailyPresenceInput,
        ByUsersDailyPresencesInput,
        GateSuggestionDto,
        MonthlySummaryInput,
        AttendancePeriodStatus,
        AttendancePeriodDto,
        PeriodClosedDto,
    ))
)]
pub(super) struct RecordsPeriodsOpenApi;
