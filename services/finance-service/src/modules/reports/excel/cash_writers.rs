use platform_core::error::AppError;
use rust_xlsxwriter::Workbook;

use super::builder::SheetCursor;
use crate::modules::reports::domain::{CashbookReport, FundCashbookReport};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::enums::CategoryDirection;

const CASHBOOK_WIDTHS: [f64; 8] = [14.0, 18.0, 22.0, 16.0, 34.0, 16.0, 16.0, 18.0];
const CASHBOOK_HEADERS: [&str; 8] = [
    "Tanggal",
    "No. Dokumen",
    "Akun Kas",
    "Pos / Dana",
    "Uraian",
    "Debit (Rp)",
    "Kredit (Rp)",
    "Saldo (Rp)",
];

const FUND_CASHBOOK_WIDTHS: [f64; 6] = [16.0, 28.0, 14.0, 18.0, 18.0, 18.0];
const UNCATEGORIZED_LABEL: &str = "Mutasi Tanpa Kategori (Transfer / Saldo Awal)";
const FUND_CASHBOOK_HEADERS: [&str; 6] = [
    "Kode Kategori",
    "Nama Kategori",
    "Arah",
    "Debit (Rp)",
    "Kredit (Rp)",
    "Netto (Rp)",
];

pub(super) fn write_cashbook_sheet(
    workbook: &mut Workbook,
    report: &CashbookReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = format!("Periode: {} s.d. {}", report.from_date, report.to_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Buku Kas Umum",
        &CASHBOOK_WIDTHS,
        profile,
        "BUKU KAS UMUM (BKU)",
        &period,
    )?;
    cur.write_header_row(&CASHBOOK_HEADERS)?;
    cur.write_text_and_money_row(
        &["", "", "", "", "Saldo Awal Periode"],
        &[0, 0, report.opening_balance],
        true,
    )?;
    for entry in &report.entries {
        let date = entry.entry_date.to_string();
        cur.write_text_and_money_row(
            &[
                &date,
                &entry.entry_number,
                &entry.cash_account_name,
                entry.fund_name.as_deref().unwrap_or("-"),
                &entry.description,
            ],
            &[entry.debit, entry.credit, entry.running_balance],
            false,
        )?;
    }
    cur.write_text_and_money_row(
        &["", "", "", "", "Saldo Akhir Periode"],
        &[
            report.total_debit,
            report.total_credit,
            report.ending_balance,
        ],
        true,
    )
}

pub(super) fn write_fund_cashbook_sheet(
    workbook: &mut Workbook,
    report: &FundCashbookReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let title = report.fund.as_ref().map_or_else(
        || "BUKU KAS PER POS / DANA".to_owned(),
        |fund| format!("BUKU KAS POS {}", fund.name.to_uppercase()),
    );
    let period = format!("Periode: {} s.d. {}", report.from_date, report.to_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Buku Kas Per Pos",
        &FUND_CASHBOOK_WIDTHS,
        profile,
        &title,
        &period,
    )?;
    cur.write_header_row(&FUND_CASHBOOK_HEADERS)?;
    cur.write_text_and_money_row(
        &["", "Saldo Awal Pos", ""],
        &[0, 0, report.opening_balance],
        true,
    )?;
    for item in &report.category_breakdown {
        cur.write_text_and_money_row(
            &[
                item.category_code.as_deref().unwrap_or("-"),
                item.category_name.as_deref().unwrap_or(UNCATEGORIZED_LABEL),
                item.direction.map_or("TRANSFER", CategoryDirection::as_str),
            ],
            &[item.debit, item.credit, item.net],
            false,
        )?;
    }
    cur.write_text_and_money_row(
        &["", "Saldo Akhir Pos", ""],
        &[
            report.total_debit,
            report.total_credit,
            report.ending_balance,
        ],
        true,
    )
}
