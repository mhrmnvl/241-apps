use platform_core::error::AppError;
use rust_xlsxwriter::Workbook;

use super::builder::SheetCursor;
use crate::modules::reports::domain::{ArrearsReport, SavingsRecapReport};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::enums::PayerKind;

const ARREARS_WIDTHS: [f64; 9] = [6.0, 14.0, 18.0, 32.0, 18.0, 14.0, 22.0, 22.0, 22.0];
const ARREARS_HEADERS: [&str; 9] = [
    "No",
    "Jenis",
    "NIS / No. Reg",
    "Nama Pembayar",
    "Kelas / Gelombang",
    "Jml Tagihan",
    "Cicilan Berjalan (Rp)",
    "Menunggak / Jatuh Tempo (Rp)",
    "Total Sisa Piutang (Rp)",
];

const SAVINGS_WIDTHS: [f64; 7] = [6.0, 16.0, 32.0, 14.0, 20.0, 20.0, 20.0];
const SAVINGS_HEADERS: [&str; 7] = [
    "No",
    "NIS",
    "Nama Santri",
    "Status",
    "Total Setoran (Rp)",
    "Total Penarikan (Rp)",
    "Saldo Tabungan (Rp)",
];

pub(super) fn write_arrears_sheet(
    workbook: &mut Workbook,
    report: &ArrearsReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let subtitle = format!("Per Tanggal: {}", report.as_of_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Rekap Tunggakan",
        &ARREARS_WIDTHS,
        profile,
        "REKAP PIUTANG & TUNGGAKAN SANTRI / PPDB",
        &subtitle,
    )?;
    cur.write_header_row(&ARREARS_HEADERS)?;

    for (idx, item) in report.items.iter().enumerate() {
        let kind_label = match item.payer_kind {
            PayerKind::Applicant => "CALON PPDB",
            PayerKind::Student => "SANTRI",
        };
        let group = item
            .grade_name
            .as_deref()
            .or(item.wave_name.as_deref())
            .unwrap_or("-");
        cur.write_count_cell(0, idx + 1, false)?;
        cur.write_str_cell(1, kind_label, false)?;
        cur.write_str_cell(2, &item.payer_code, false)?;
        cur.write_str_cell(3, &item.payer_name, false)?;
        cur.write_str_cell(4, group, false)?;
        cur.write_count_cell(5, item.open_bill_count, false)?;
        cur.write_amount_cell(6, item.running_installment_remaining, false)?;
        cur.write_amount_cell(7, item.overdue_amount, false)?;
        cur.write_amount_cell(8, item.total_remaining, false)?;
        cur.advance_row();
    }

    for (col, text) in [(0, ""), (1, ""), (2, ""), (3, "TOTAL"), (4, "")] {
        cur.write_str_cell(col, text, true)?;
    }
    cur.write_count_cell(5, report.totals.open_bill_count, true)?;
    cur.write_amount_cell(6, report.totals.running_installment_remaining, true)?;
    cur.write_amount_cell(7, report.totals.overdue_amount, true)?;
    cur.write_amount_cell(8, report.totals.total_remaining, true)?;
    cur.advance_row();
    Ok(())
}

pub(super) fn write_savings_recap_sheet(
    workbook: &mut Workbook,
    report: &SavingsRecapReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let subtitle = format!("Per Tanggal: {}", report.as_of_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Rekap Tabungan",
        &SAVINGS_WIDTHS,
        profile,
        "REKAP TABUNGAN SANTRI",
        &subtitle,
    )?;
    cur.write_header_row(&SAVINGS_HEADERS)?;

    for (idx, item) in report.items.iter().enumerate() {
        let fallback_id = item.user_id.to_string();
        let name = item.student_name.as_deref().unwrap_or(&fallback_id);
        let status = if item.is_active { "AKTIF" } else { "NONAKTIF" };
        cur.write_count_cell(0, idx + 1, false)?;
        cur.write_str_cell(1, item.nis.as_deref().unwrap_or("-"), false)?;
        cur.write_str_cell(2, name, false)?;
        cur.write_str_cell(3, status, false)?;
        cur.write_amount_cell(4, item.total_deposits, false)?;
        cur.write_amount_cell(5, item.total_withdrawals, false)?;
        cur.write_amount_cell(6, item.current_balance, false)?;
        cur.advance_row();
    }

    cur.write_text_and_money_row(
        &["", "", "TOTAL LIABILITAS TABUNGAN", ""],
        &[
            report.totals.total_deposits,
            report.totals.total_withdrawals,
            report.totals.total_savings_liability,
        ],
        true,
    )
}
