use platform_core::error::AppError;
use rust_xlsxwriter::Workbook;

use super::builder::SheetCursor;
use crate::modules::reports::domain::{
    ActivityLineRow, ActivityReport, BalanceSheetReport, TriColumnAmount,
};
use crate::platform::identity_lookup::SchoolProfileRef;

const ISAK35_WIDTHS: [f64; 5] = [12.0, 38.0, 18.0, 18.0, 18.0];
const ACTIVITY_HEADERS: [&str; 5] = [
    "Kode",
    "Pos Aktivitas",
    "Tanpa Pembatasan",
    "Dengan Pembatasan",
    "Total",
];
const BALANCE_SHEET_HEADERS: [&str; 5] = [
    "Kode",
    "Akun",
    "Tanpa Pembatasan",
    "Dengan Pembatasan",
    "Total",
];

pub(super) fn write_activity_sheet(
    workbook: &mut Workbook,
    report: &ActivityReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = format!("Periode: {} s.d. {}", report.from_date, report.to_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Laporan Aktivitas",
        &ISAK35_WIDTHS,
        profile,
        "LAPORAN AKTIVITAS (ISAK 35)",
        &period,
    )?;
    cur.write_header_row(&ACTIVITY_HEADERS)?;

    cur.write_heading(1, "PENDAPATAN")?;
    write_account_rows(&mut cur, &report.revenues)?;
    for contra in &report.contra_revenues {
        let label = format!("{} (Pengurang)", contra.account_name);
        write_tri_row(
            &mut cur,
            &contra.account_code,
            &label,
            TriColumnAmount {
                unrestricted: contra.unrestricted.saturating_neg(),
                restricted: contra.restricted.saturating_neg(),
                total: contra.total.saturating_neg(),
            },
            false,
        )?;
    }
    write_tri_row(&mut cur, "", "Pendapatan Neto", report.net_revenue, true)?;

    cur.write_heading(1, "BEBAN")?;
    write_account_rows(&mut cur, &report.expenses)?;
    write_tri_row(&mut cur, "", "Total Beban", report.total_expense, true)?;

    write_activity_summary(&mut cur, report)
}

fn write_activity_summary(
    cur: &mut SheetCursor<'_>,
    report: &ActivityReport,
) -> Result<(), AppError> {
    write_tri_row(cur, "", "SURPLUS / (DEFISIT)", report.surplus_deficit, true)?;
    write_tri_row(
        cur,
        "",
        "Reklasifikasi Antar Pembatasan",
        report.net_asset_reclassification,
        false,
    )?;
    write_tri_row(
        cur,
        "",
        "Perubahan Aset Neto Lainnya (Saldo Awal / Penyesuaian)",
        report.net_asset_other_changes,
        false,
    )?;
    write_tri_row(
        cur,
        "",
        "Kenaikan / (Penurunan) Aset Neto",
        report.change_in_net_assets,
        true,
    )?;
    write_tri_row(
        cur,
        "",
        "Aset Neto Awal Periode",
        report.beginning_net_assets,
        false,
    )?;
    write_tri_row(
        cur,
        "",
        "Aset Neto Akhir Periode",
        report.ending_net_assets,
        true,
    )
}

pub(super) fn write_balance_sheet_sheet(
    workbook: &mut Workbook,
    report: &BalanceSheetReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<(), AppError> {
    let sheet = workbook.add_worksheet();
    let period = format!("Per Tanggal: {}", report.as_of_date);
    let mut cur = SheetCursor::new(
        sheet,
        "Laporan Posisi Keuangan",
        &ISAK35_WIDTHS,
        profile,
        "LAPORAN POSISI KEUANGAN / NERACA (ISAK 35)",
        &period,
    )?;
    cur.write_header_row(&BALANCE_SHEET_HEADERS)?;

    cur.write_heading(1, "ASET")?;
    write_account_rows(&mut cur, &report.asset_items)?;
    write_tri_row(&mut cur, "", "TOTAL ASET", report.totals.assets, true)?;

    cur.write_heading(1, "LIABILITAS")?;
    write_account_rows(&mut cur, &report.liability_items)?;
    write_tri_row(
        &mut cur,
        "",
        "TOTAL LIABILITAS",
        report.totals.liabilities,
        true,
    )?;

    cur.write_heading(1, "ASET NETO")?;
    write_account_rows(&mut cur, &report.net_asset_items)?;
    write_tri_row(
        &mut cur,
        "",
        "Akumulasi Surplus / (Defisit)",
        report.accumulated_surplus,
        false,
    )?;
    write_tri_row(
        &mut cur,
        "",
        "TOTAL ASET NETO",
        report.totals.net_assets,
        true,
    )?;
    write_tri_row(
        &mut cur,
        "",
        "TOTAL LIABILITAS DAN ASET NETO",
        report.totals.liabilities_and_net_assets,
        true,
    )
}

fn write_account_rows(cur: &mut SheetCursor<'_>, rows: &[ActivityLineRow]) -> Result<(), AppError> {
    for row in rows {
        write_tri_row(
            cur,
            &row.account_code,
            &row.account_name,
            TriColumnAmount {
                unrestricted: row.unrestricted,
                restricted: row.restricted,
                total: row.total,
            },
            false,
        )?;
    }
    Ok(())
}

fn write_tri_row(
    cur: &mut SheetCursor<'_>,
    code: &str,
    name: &str,
    tri: TriColumnAmount,
    is_total: bool,
) -> Result<(), AppError> {
    cur.write_text_and_money_row(
        &[code, name],
        &[tri.unrestricted, tri.restricted, tri.total],
        is_total,
    )
}
