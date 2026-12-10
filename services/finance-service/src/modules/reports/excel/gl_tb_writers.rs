use platform_core::error::AppError;
use rust_xlsxwriter::Workbook;

use super::builder::SheetCursor;
use crate::modules::reports::domain::{
    GeneralLedgerAccount, GeneralLedgerReport, TrialBalanceReport,
};
use crate::platform::identity_lookup::SchoolProfileRef;

const GL_WIDTHS: [f64; 7] = [14.0, 18.0, 14.0, 36.0, 16.0, 16.0, 18.0];
const GL_HEADERS: [&str; 7] = [
    "Tanggal",
    "No. Jurnal",
    "Pos",
    "Uraian",
    "Debit (Rp)",
    "Kredit (Rp)",
    "Saldo (Rp)",
];

const TB_WIDTHS: [f64; 8] = [12.0, 34.0, 16.0, 16.0, 16.0, 16.0, 16.0, 16.0];
const TB_HEADERS: [&str; 8] = [
    "Kode",
    "Nama Akun",
    "Awal Debit",
    "Awal Kredit",
    "Mutasi Debit",
    "Mutasi Kredit",
    "Akhir Debit",
    "Akhir Kredit",
];

pub(super) fn write_general_ledger_sheet(
    workbook: &mut Workbook,
    report: &GeneralLedgerReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = format!("Periode: {} s.d. {}", report.from_date, report.to_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Buku Besar",
        &GL_WIDTHS,
        profile,
        "BUKU BESAR (GENERAL LEDGER)",
        &period,
    )?;
    for account in &report.accounts {
        write_gl_account_block(&mut cur, account)?;
    }
    Ok(())
}

fn write_gl_account_block(
    cur: &mut SheetCursor<'_>,
    account: &GeneralLedgerAccount,
) -> Result<(), AppError> {
    let heading = format!(
        "{} - {} ({})",
        account.account_code, account.account_name, account.normal_balance
    );
    cur.write_heading(0, &heading)?;
    cur.write_header_row(&GL_HEADERS)?;
    cur.write_text_and_money_row(
        &["", "", "", "Saldo Awal"],
        &[0, 0, account.opening_balance],
        false,
    )?;
    for entry in &account.entries {
        let date = entry.entry_date.to_string();
        cur.write_text_and_money_row(
            &[
                &date,
                &entry.entry_number,
                entry.fund_name.as_deref().unwrap_or("-"),
                &entry.description,
            ],
            &[entry.debit, entry.credit, entry.running_balance],
            false,
        )?;
    }
    let closing = format!("Saldo Akhir {}", account.account_code);
    cur.write_text_and_money_row(
        &["", "", "", &closing],
        &[
            account.total_debit,
            account.total_credit,
            account.ending_balance,
        ],
        true,
    )?;
    cur.advance_row();
    Ok(())
}

pub(super) fn write_trial_balance_sheet(
    workbook: &mut Workbook,
    report: &TrialBalanceReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = report.from_date.map_or_else(
        || format!("Per Tanggal: {}", report.as_of_date),
        |from| format!("Periode: {from} s.d. {}", report.as_of_date),
    );
    let mut cur = SheetCursor::new(
        sheet,
        "Neraca Saldo",
        &TB_WIDTHS,
        profile,
        "NERACA SALDO (TRIAL BALANCE)",
        &period,
    )?;
    cur.write_header_row(&TB_HEADERS)?;
    for row in &report.rows {
        cur.write_text_and_money_row(
            &[&row.account_code, &row.account_name],
            &[
                row.opening_debit,
                row.opening_credit,
                row.period_debit,
                row.period_credit,
                row.ending_debit,
                row.ending_credit,
            ],
            false,
        )?;
    }
    cur.write_text_and_money_row(
        &["", "TOTAL"],
        &[
            report.total_opening_debit,
            report.total_opening_credit,
            report.total_period_debit,
            report.total_period_credit,
            report.total_debit,
            report.total_credit,
        ],
        true,
    )
}
