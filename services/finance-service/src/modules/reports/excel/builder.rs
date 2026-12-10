use std::fmt::Display;

use platform_core::error::AppError;
use rust_xlsxwriter::{Format, FormatBorder, Workbook, Worksheet};

use super::{cash_flow_writer, cash_writers, gl_tb_writers, isak35_writers, stage2_writers};
use crate::modules::reports::domain::ReportExportPayload;
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::excel::{
    bold_idr_format, finalize_workbook, header_format, idr_format, write_idr_amount,
    write_idr_header,
};

pub(crate) fn build_report_workbook(
    payload: &ReportExportPayload,
    profile: Option<&SchoolProfileRef>,
) -> Result<Vec<u8>, AppError> {
    let mut workbook = Workbook::new();
    match payload {
        ReportExportPayload::Cashbook(r) => {
            cash_writers::write_cashbook_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::FundCashbook(r) => {
            cash_writers::write_fund_cashbook_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::GeneralLedger(r) => {
            gl_tb_writers::write_general_ledger_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::TrialBalance(r) => {
            gl_tb_writers::write_trial_balance_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::Activity(r) => {
            isak35_writers::write_activity_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::BalanceSheet(r) => {
            isak35_writers::write_balance_sheet_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::CashFlow(r) => {
            cash_flow_writer::write_cash_flow_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::Arrears(r) => {
            stage2_writers::write_arrears_sheet(&mut workbook, r, profile)?;
        }
        ReportExportPayload::SavingsRecap(r) => {
            stage2_writers::write_savings_recap_sheet(&mut workbook, r, profile)?;
        }
    }
    finalize_workbook(workbook)
}

pub(super) struct SheetCursor<'a> {
    sheet: &'a mut Worksheet,
    row: u32,
    bold: Format,
    header: Format,
    money: Format,
    total_label: Format,
    total_money: Format,
}

impl<'a> SheetCursor<'a> {
    pub(super) fn new(
        sheet: &'a mut Worksheet,
        name: &str,
        widths: &[f64],
        profile: Option<&SchoolProfileRef>,
        title: &str,
        subtitle: &str,
    ) -> Result<Self, AppError> {
        sheet.set_name(name).map_err(xlsx_err)?;
        for (idx, &width) in widths.iter().enumerate() {
            let col = col_u16(idx);
            sheet.set_column_width(col, width).map_err(xlsx_err)?;
        }
        let col_count = col_u16(widths.len());
        let next_row = write_idr_header(sheet, profile, title, subtitle, col_count)?;
        Ok(Self {
            sheet,
            row: next_row,
            bold: Format::new().set_bold(),
            header: header_format(),
            money: idr_format(),
            total_label: Format::new()
                .set_bold()
                .set_border_top(FormatBorder::Thin)
                .set_border_bottom(FormatBorder::Double),
            total_money: bold_idr_format(),
        })
    }

    pub(super) fn write_header_row(&mut self, headers: &[&str]) -> Result<(), AppError> {
        for (idx, title) in headers.iter().enumerate() {
            self.sheet
                .write_string_with_format(self.row, col_u16(idx), *title, &self.header)
                .map_err(xlsx_err)?;
        }
        self.row += 1;
        Ok(())
    }

    pub(super) fn write_heading(&mut self, col: u16, text: &str) -> Result<(), AppError> {
        self.sheet
            .write_string_with_format(self.row, col, text, &self.bold)
            .map_err(xlsx_err)?;
        self.row += 1;
        Ok(())
    }

    pub(super) fn write_text_and_money_row(
        &mut self,
        texts: &[&str],
        amounts: &[i64],
        is_total: bool,
    ) -> Result<(), AppError> {
        for (idx, text) in texts.iter().enumerate() {
            self.write_str_cell(col_u16(idx), text, is_total)?;
        }
        let base = texts.len();
        for (idx, &amount) in amounts.iter().enumerate() {
            self.write_amount_cell(col_u16(base + idx), amount, is_total)?;
        }
        self.row += 1;
        Ok(())
    }

    pub(super) fn write_str_cell(
        &mut self,
        col: u16,
        text: &str,
        is_total: bool,
    ) -> Result<(), AppError> {
        if is_total {
            self.sheet
                .write_string_with_format(self.row, col, text, &self.total_label)
                .map_err(xlsx_err)?;
        } else {
            self.sheet
                .write_string(self.row, col, text)
                .map_err(xlsx_err)?;
        }
        Ok(())
    }

    pub(super) fn write_count_cell(
        &mut self,
        col: u16,
        count: usize,
        is_total: bool,
    ) -> Result<(), AppError> {
        let value = f64::from(u32::try_from(count).unwrap_or(u32::MAX));
        if is_total {
            self.sheet
                .write_number_with_format(self.row, col, value, &self.total_label)
                .map_err(xlsx_err)?;
        } else {
            self.sheet
                .write_number(self.row, col, value)
                .map_err(xlsx_err)?;
        }
        Ok(())
    }

    pub(super) fn write_amount_cell(
        &mut self,
        col: u16,
        amount: i64,
        is_total: bool,
    ) -> Result<(), AppError> {
        let fmt = if is_total {
            &self.total_money
        } else {
            &self.money
        };
        write_idr_amount(self.sheet, self.row, col, amount, fmt)
    }

    pub(super) fn advance_row(&mut self) {
        self.row += 1;
    }
}

fn col_u16(idx: usize) -> u16 {
    u16::try_from(idx).unwrap_or(u16::MAX)
}

fn xlsx_err(err: impl Display) -> AppError {
    AppError::internal(format!("xlsx write error: {err}"))
}
