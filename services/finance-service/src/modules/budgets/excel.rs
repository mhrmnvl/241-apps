use std::fmt::Display;

use platform_core::error::AppError;
use rust_xlsxwriter::{Format, FormatBorder, Workbook, Worksheet};

use crate::modules::budgets::domain::{
    BudgetPlanRecord, BudgetRealizationLine, BudgetRealizationReport,
};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::enums::CategoryDirection;
use crate::shared::excel::{
    bold_idr_format, finalize_workbook, header_format, idr_format, write_idr_amount,
    write_idr_header,
};

const COL_WIDTHS: [f64; 8] = [22.0, 20.0, 32.0, 12.0, 18.0, 18.0, 18.0, 14.0];
const HEADERS: [&str; 8] = [
    "Pos / Dana",
    "Kode Kategori",
    "Nama Kategori",
    "Arah",
    "Pagu / Target (Rp)",
    "Realisasi (Rp)",
    "Sisa / Selisih (Rp)",
    "Serapan (%)",
];

pub(super) fn realization_export_filename(plan: &BudgetPlanRecord) -> String {
    format!(
        "realisasi-rapbm-v{}-{}-{}.xlsx",
        plan.version, plan.start_date, plan.end_date
    )
}

pub(super) fn build_realization_workbook(
    report: &BudgetRealizationReport,
    profile: Option<&SchoolProfileRef>,
) -> Result<Vec<u8>, AppError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    let mut w = SheetWriter::new(sheet, report, profile)?;
    w.write_direction(report, CategoryDirection::Inflow)?;
    w.row += 1;
    w.write_direction(report, CategoryDirection::Outflow)?;
    w.write_unbudgeted(&report.unbudgeted_lines)?;
    w.row += 1;
    let t = &report.totals;
    let planned_surplus = t.planned_inflow.saturating_sub(t.planned_outflow);
    let realized_surplus = t
        .total_inflow_realized
        .saturating_sub(t.total_outflow_realized);
    w.total_row(
        "SURPLUS / (DEFISIT) BERSIH",
        planned_surplus,
        realized_surplus,
        "",
    )?;
    finalize_workbook(workbook)
}

struct SheetWriter<'a> {
    sheet: &'a mut Worksheet,
    row: u32,
    bold: Format,
    money: Format,
    total_label: Format,
    total_money: Format,
}

impl<'a> SheetWriter<'a> {
    fn new(
        sheet: &'a mut Worksheet,
        report: &BudgetRealizationReport,
        profile: Option<&SchoolProfileRef>,
    ) -> Result<Self, AppError> {
        sheet.set_name("Realisasi RAPBM").map_err(xlsx_err)?;
        for (i, &width) in COL_WIDTHS.iter().enumerate() {
            sheet
                .set_column_width(u16::try_from(i).unwrap_or(0), width)
                .map_err(xlsx_err)?;
        }
        let p = &report.plan;
        let sub = format!(
            "{} (Versi {} - {}) | Periode: {} s.d. {}",
            p.name, p.version, p.status, p.start_date, p.end_date
        );
        let row = write_idr_header(
            sheet,
            profile,
            "LAPORAN REALISASI ANGGARAN (RAPBM)",
            &sub,
            8,
        )?;
        let hdr = header_format();
        for (i, title) in HEADERS.iter().enumerate() {
            let col = u16::try_from(i).unwrap_or(0);
            sheet
                .write_string_with_format(row, col, *title, &hdr)
                .map_err(xlsx_err)?;
        }
        Ok(Self {
            sheet,
            row: row + 1,
            bold: Format::new().set_bold(),
            money: idr_format(),
            total_label: Format::new()
                .set_bold()
                .set_border_top(FormatBorder::Thin)
                .set_border_bottom(FormatBorder::Double),
            total_money: bold_idr_format(),
        })
    }

    fn heading_row(&mut self, text: &str) -> Result<(), AppError> {
        self.sheet
            .write_string_with_format(self.row, 0, text, &self.bold)
            .map_err(xlsx_err)?;
        self.row += 1;
        Ok(())
    }

    fn write_direction(
        &mut self,
        report: &BudgetRealizationReport,
        dir: CategoryDirection,
    ) -> Result<(), AppError> {
        let t = &report.totals;
        let (heading, total_label, planned, realized, pct) = match dir {
            CategoryDirection::Inflow => (
                "PENDAPATAN / PENERIMAAN (INFLOW)",
                "Total Penerimaan RAPBM",
                t.planned_inflow,
                t.realized_inflow,
                t.inflow_realization_percent,
            ),
            CategoryDirection::Outflow => (
                "BELANJA / PENGELUARAN (OUTFLOW)",
                "Total Pengeluaran RAPBM",
                t.planned_outflow,
                t.realized_outflow,
                t.outflow_absorption_percent,
            ),
        };
        self.heading_row(heading)?;
        for line in report.lines.iter().filter(|l| l.direction == dir) {
            self.line_row(line)?;
        }
        self.total_row(total_label, planned, realized, &fmt_pct(pct))
    }

    fn write_unbudgeted(&mut self, lines: &[BudgetRealizationLine]) -> Result<(), AppError> {
        if lines.is_empty() {
            return Ok(());
        }
        self.row += 1;
        self.heading_row("REALISASI DI LUAR PAGU (UNBUDGETED)")?;
        for line in lines {
            self.line_row(line)?;
        }
        Ok(())
    }

    fn line_row(&mut self, line: &BudgetRealizationLine) -> Result<(), AppError> {
        let cols = [
            line.fund_name.as_str(),
            line.category_code.as_str(),
            line.category_name.as_str(),
            line.direction.as_str(),
        ];
        for (i, text) in cols.iter().enumerate() {
            let col = u16::try_from(i).unwrap_or(0);
            self.sheet
                .write_string(self.row, col, *text)
                .map_err(xlsx_err)?;
        }
        write_idr_amount(self.sheet, self.row, 4, line.planned_amount, &self.money)?;
        write_idr_amount(self.sheet, self.row, 5, line.realized_amount, &self.money)?;
        write_idr_amount(self.sheet, self.row, 6, line.remaining_amount, &self.money)?;
        let pct = fmt_pct(line.absorption_percent);
        self.sheet
            .write_string(self.row, 7, pct)
            .map_err(xlsx_err)?;
        self.row += 1;
        Ok(())
    }

    fn total_row(
        &mut self,
        label: &str,
        planned: i64,
        realized: i64,
        pct: &str,
    ) -> Result<(), AppError> {
        let (s, r, lf) = (&mut *self.sheet, self.row, &self.total_label);
        for (col, text) in [(0, label), (1, ""), (2, ""), (3, ""), (7, pct)] {
            s.write_string_with_format(r, col, text, lf)
                .map_err(xlsx_err)?;
        }
        write_idr_amount(s, r, 4, planned, &self.total_money)?;
        write_idr_amount(s, r, 5, realized, &self.total_money)?;
        write_idr_amount(s, r, 6, planned.saturating_sub(realized), &self.total_money)?;
        self.row += 1;
        Ok(())
    }
}

fn fmt_pct(pct: Option<f64>) -> String {
    pct.map_or_else(|| "-".to_owned(), |v| format!("{v:.2}%"))
}

fn xlsx_err(err: impl Display) -> AppError {
    AppError::internal(format!("xlsx write error: {err}"))
}
