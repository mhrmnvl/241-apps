pub mod correction;
pub mod day_status;
pub mod models;
pub mod summary;

pub use correction::CorrectionChange;
pub use day_status::{
    ArrivalVerdict, UpsertScanCheckInInput, evaluate_arrival, evaluate_departure,
};
pub use models::{
    CorrectableField, DailyPresenceDto, DailyPresenceRow, PatchPlan, PresenceCorrectionRow,
    PresenceDayStatus, PresenceValueSource,
};
pub use summary::{
    DailySummaryRow, MonthlyPresenceSummaryDto, MonthlySummaryTotals, PresenceRecapDto,
    PresenceRecapExportRowDto, PresenceRecapRowDto, RecapPeriodDto, compute_attendance_rate,
    deduplicate_preserve_order, summarize_daily_rows,
};
