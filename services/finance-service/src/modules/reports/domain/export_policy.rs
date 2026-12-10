use platform_core::error::AppError;

use super::types::{ExportFormat, ReportExportPayload, ReportType};

pub fn parse_report_type(raw: &str) -> Result<ReportType, AppError> {
    match raw {
        "cashbook" => Ok(ReportType::Cashbook),
        "fund-cashbook" => Ok(ReportType::FundCashbook),
        "general-ledger" => Ok(ReportType::GeneralLedger),
        "trial-balance" => Ok(ReportType::TrialBalance),
        "activity" => Ok(ReportType::Activity),
        "balance-sheet" => Ok(ReportType::BalanceSheet),
        "cash-flow" => Ok(ReportType::CashFlow),
        "arrears" => Ok(ReportType::Arrears),
        "savings-recap" => Ok(ReportType::SavingsRecap),
        _ => Err(AppError::bad_request(format!(
            "Unsupported report type: {raw}"
        ))),
    }
}

pub fn parse_export_format(raw: Option<&str>) -> Result<ExportFormat, AppError> {
    match raw.unwrap_or("xlsx") {
        "xlsx" => Ok(ExportFormat::Xlsx),
        other => Err(AppError::bad_request(format!(
            "Unsupported export format: {other}"
        ))),
    }
}

#[must_use]
pub fn build_export_filename(payload: &ReportExportPayload, format: ExportFormat) -> String {
    let ext = match format {
        ExportFormat::Xlsx => "xlsx",
    };
    match payload {
        ReportExportPayload::Cashbook(r) => {
            format!("buku-kas-umum-{}-{}.{ext}", r.from_date, r.to_date)
        }
        ReportExportPayload::FundCashbook(r) => {
            format!("buku-kas-per-pos-{}-{}.{ext}", r.from_date, r.to_date)
        }
        ReportExportPayload::GeneralLedger(r) => {
            format!("buku-besar-{}-{}.{ext}", r.from_date, r.to_date)
        }
        ReportExportPayload::TrialBalance(r) => format!("neraca-saldo-{}.{ext}", r.as_of_date),
        ReportExportPayload::Activity(r) => {
            format!(
                "laporan-aktivitas-isak35-{}-{}.{ext}",
                r.from_date, r.to_date
            )
        }
        ReportExportPayload::BalanceSheet(r) => format!("neraca-isak35-{}.{ext}", r.as_of_date),
        ReportExportPayload::CashFlow(r) => {
            format!("laporan-arus-kas-{}-{}.{ext}", r.from_date, r.to_date)
        }
        ReportExportPayload::Arrears(r) => {
            format!("rekap-tunggakan-piutang-{}.{ext}", r.as_of_date)
        }
        ReportExportPayload::SavingsRecap(r) => {
            format!("rekap-tabungan-santri-{}.{ext}", r.as_of_date)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_report_types_and_rejects_unknown() {
        assert_eq!(
            parse_report_type("cashbook").ok(),
            Some(ReportType::Cashbook)
        );
        assert_eq!(
            parse_report_type("savings-recap").ok(),
            Some(ReportType::SavingsRecap)
        );
        assert!(parse_report_type("student-bills").is_err());
        assert_eq!(parse_export_format(None).ok(), Some(ExportFormat::Xlsx));
        assert_eq!(
            parse_export_format(Some("xlsx")).ok(),
            Some(ExportFormat::Xlsx)
        );
        assert!(parse_export_format(Some("pdf")).is_err());
    }
}
