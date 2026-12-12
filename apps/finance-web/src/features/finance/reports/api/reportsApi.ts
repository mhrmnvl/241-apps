import {
  unwrap,
  unwrapBlob,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient, identityClient } from '@/shared/api/clients'
import type {
  ActivityQuery,
  ArrearsReportQuery,
  BalanceSheetQuery,
  CashbookQuery,
  CashFlowQuery,
  ExportReportQuery,
  FundCashbookQuery,
  GeneralLedgerQuery,
  ReportType,
  SavingsCardReportQuery,
  SavingsRecapReportQuery,
  StudentBillsReportQuery,
  TrialBalanceQuery,
} from '../../shared/types'

export const reportsApi = {
  getCashbook: (query?: CashbookQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/cashbook', { params: { query } }),
    ),

  getFundCashbook: (query?: FundCashbookQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/fund-cashbook', {
        params: { query },
      }),
    ),

  getGeneralLedger: (query?: GeneralLedgerQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/general-ledger', {
        params: { query },
      }),
    ),

  getTrialBalance: (query?: TrialBalanceQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/trial-balance', {
        params: { query },
      }),
    ),

  getActivity: (query?: ActivityQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/activity', { params: { query } }),
    ),

  getBalanceSheet: (query?: BalanceSheetQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/balance-sheet', {
        params: { query },
      }),
    ),

  getCashFlow: (query?: CashFlowQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/cash-flow', { params: { query } }),
    ),

  getArrears: (query?: ArrearsReportQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/arrears', { params: { query } }),
    ),

  getStudentBills: (userId: string, query?: StudentBillsReportQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/student-bills/{userId}', {
        params: { path: { userId }, query },
      }),
    ),

  getSavingsRecap: (query?: SavingsRecapReportQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/savings-recap', {
        params: { query },
      }),
    ),

  getSavingsCard: (userId: string, query?: SavingsCardReportQuery) =>
    unwrap(
      financeClient.GET('/finance-reports/savings-card/{userId}', {
        params: { path: { userId }, query },
      }),
    ),

  exportReport: (reportType: ReportType, query?: ExportReportQuery) =>
    unwrapBlob(
      financeClient.GET('/finance-reports/{reportType}/export', {
        params: {
          path: { reportType },
          query: { format: 'xlsx', ...query },
        },
        parseAs: 'blob',
      }),
    ),

  getLetterhead: () => unwrap(identityClient.GET('/school-units/letterhead')),

  listAcademicYears: () =>
    unwrap(financeClient.GET('/finance-references/academic-years')),

  listSemesters: () =>
    unwrap(financeClient.GET('/finance-references/semesters')),
}
