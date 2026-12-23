use platform_core::error::AppError;
use rust_xlsxwriter::Workbook;

use super::builder::SheetCursor;
use crate::modules::reports::domain::{CashFlowItem, CashFlowReport};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::enums::JournalSourceType;

const CASH_FLOW_WIDTHS: [f64; 3] = [20.0, 42.0, 20.0];
const CASH_FLOW_HEADERS: [&str; 3] = ["Kode", "Uraian Arus Kas", "Jumlah (Rp)"];

pub(super) fn write_cash_flow_sheet(
    workbook: &mut Workbook,
    report: &CashFlowReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = format!("Periode: {} s.d. {}", report.from_date, report.to_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Laporan Arus Kas",
        &CASH_FLOW_WIDTHS,
        profile,
        "LAPORAN ARUS KAS",
        &period,
    )?;
    cur.write_header_row(&CASH_FLOW_HEADERS)?;
    write_cash_flow_section(
        &mut cur,
        "AKTIVITAS OPERASIONAL",
        &report.operating_items,
        "Arus Kas Bersih Aktivitas Operasional",
        report.net_operating,
    )?;
    write_cash_flow_section(
        &mut cur,
        "AKTIVITAS INVESTASI",
        &report.investing_items,
        "Arus Kas Bersih Aktivitas Investasi",
        report.net_investing,
    )?;
    write_cash_flow_section(
        &mut cur,
        "AKTIVITAS PENDANAAN / TABUNGAN SANTRI",
        &report.financing_items,
        "Arus Kas Bersih Aktivitas Pendanaan",
        report.net_financing,
    )?;
    write_cash_flow_tail(&mut cur, report)
}

fn write_cash_flow_tail(
    cur: &mut SheetCursor<'_>,
    report: &CashFlowReport,
) -> Result<(), AppError> {
    if !report.adjustment_items.is_empty() {
        write_cash_flow_section(
            cur,
            "SALDO AWAL & PENYESUAIAN KAS PERIODE",
            &report.adjustment_items,
            "Total Penyesuaian Kas Periode",
            report.net_adjustments,
        )?;
    }
    cur.advance_row();
    cur.write_text_and_money_row(
        &["", "Kenaikan / (Penurunan) Kas Bersih"],
        &[report.net_cash_change],
        false,
    )?;
    cur.write_text_and_money_row(
        &["", "Saldo Kas Awal Periode"],
        &[report.opening_cash],
        false,
    )?;
    cur.write_text_and_money_row(
        &["", "Saldo Kas Akhir Periode"],
        &[report.ending_cash],
        true,
    )
}

fn write_cash_flow_section(
    cur: &mut SheetCursor<'_>,
    heading: &str,
    items: &[CashFlowItem],
    subtotal_label: &str,
    subtotal: i64,
) -> Result<(), AppError> {
    cur.write_heading(1, heading)?;
    for item in items {
        let label = item
            .category_name
            .as_deref()
            .unwrap_or_else(|| source_label(item.source_type));
        cur.write_text_and_money_row(&[&item.code, label], &[item.amount], false)?;
    }
    cur.write_text_and_money_row(&["", subtotal_label], &[subtotal], true)
}

const fn source_label(source_type: JournalSourceType) -> &'static str {
    match source_type {
        JournalSourceType::OpeningBalance => "Saldo Awal Kas",
        JournalSourceType::CashInflow => "Penerimaan Kas Lainnya",
        JournalSourceType::CashOutflow => "Pengeluaran Kas Lainnya",
        JournalSourceType::CashTransfer => "Mutasi Antar Kas/Bank",
        JournalSourceType::FundTransfer => "Mutasi Antar Pos/Dana",
        JournalSourceType::BillIssue => "Penerbitan Tagihan",
        JournalSourceType::BillPayment => "Pembayaran Tagihan Santri",
        JournalSourceType::BillWaiver => "Potongan Tagihan",
        JournalSourceType::BillWriteoff => "Penghapusan Piutang",
        JournalSourceType::SavingsDeposit => "Setoran Tabungan Santri",
        JournalSourceType::SavingsWithdrawal => "Penarikan Tabungan Santri",
        JournalSourceType::AdmissionImport => "Penerimaan Pendaftaran PPDB",
        JournalSourceType::PayrollImport => "Pembayaran Gaji Pegawai",
        JournalSourceType::ManualAdjustment => "Penyesuaian Kas Manual",
        JournalSourceType::Reversal => "Koreksi / Jurnal Balik",
    }
}
