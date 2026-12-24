import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import type {
  AcademicYearRefItem,
  ActivityQuery,
  ActivityReport,
  ArrearsReport,
  ArrearsReportQuery,
  BalanceSheetQuery,
  BalanceSheetReport,
  CashbookQuery,
  CashbookReport,
  CashFlowQuery,
  CashFlowReport,
  DateRangeValue,
  ExportReportQuery,
  FundCashbookQuery,
  FundCashbookReport,
  GeneralLedgerQuery,
  GeneralLedgerReport,
  ReportType,
  SavingsCardReport,
  SavingsCardReportQuery,
  SavingsRecapReport,
  SavingsRecapReportQuery,
  SchoolUnitLetterhead,
  SemesterRefItem,
  StudentBillsReport,
  StudentBillsReportQuery,
  TrialBalanceQuery,
  TrialBalanceReport,
} from '../../shared/types'
import { reportsApi } from '../api/reportsApi'

const EXPORT_PREFIX: Record<ReportType, string> = {
  cashbook: 'buku-kas-umum',
  'fund-cashbook': 'buku-kas-per-pos',
  'general-ledger': 'buku-besar',
  'trial-balance': 'neraca-saldo',
  activity: 'laporan-aktivitas-isak35',
  'balance-sheet': 'neraca-isak35',
  'cash-flow': 'laporan-arus-kas',
  arrears: 'laporan-tunggakan',
  'savings-recap': 'rekap-tabungan',
}

export function defaultMonthDateRange(): DateRangeValue {
  const end = todayWib()
  return {
    start: `${end.slice(0, 7)}-01`,
    end,
  }
}

export function buildExportFilename(
  reportType: ReportType,
  query?: ExportReportQuery,
): string {
  const prefix = EXPORT_PREFIX[reportType]
  if (
    reportType === 'balance-sheet' ||
    reportType === 'trial-balance' ||
    reportType === 'arrears' ||
    reportType === 'savings-recap'
  ) {
    const asOf = query?.asOfDate ?? query?.dateTo ?? todayWib()
    return `${prefix}-${asOf}.xlsx`
  }
  const from = query?.dateFrom ?? defaultMonthDateRange().start
  const to = query?.dateTo ?? todayWib()
  return `${prefix}-${from}-${to}.xlsx`
}

export const reportsService = {
  getCashbook: (query?: CashbookQuery): Promise<CashbookReport> =>
    reportsApi.getCashbook(query),

  getFundCashbook: (query?: FundCashbookQuery): Promise<FundCashbookReport> =>
    reportsApi.getFundCashbook(query),

  getGeneralLedger: (
    query?: GeneralLedgerQuery,
  ): Promise<GeneralLedgerReport> => reportsApi.getGeneralLedger(query),

  getTrialBalance: (query?: TrialBalanceQuery): Promise<TrialBalanceReport> =>
    reportsApi.getTrialBalance(query),

  getActivity: (query?: ActivityQuery): Promise<ActivityReport> =>
    reportsApi.getActivity(query),

  getBalanceSheet: (query?: BalanceSheetQuery): Promise<BalanceSheetReport> =>
    reportsApi.getBalanceSheet(query),

  getCashFlow: (query?: CashFlowQuery): Promise<CashFlowReport> =>
    reportsApi.getCashFlow(query),

  getArrears: (query?: ArrearsReportQuery): Promise<ArrearsReport> =>
    reportsApi.getArrears(query),

  getStudentBills: (
    userId: string,
    query?: StudentBillsReportQuery,
  ): Promise<StudentBillsReport> => reportsApi.getStudentBills(userId, query),

  getSavingsRecap: (
    query?: SavingsRecapReportQuery,
  ): Promise<SavingsRecapReport> => reportsApi.getSavingsRecap(query),

  getSavingsCard: (
    userId: string,
    query?: SavingsCardReportQuery,
  ): Promise<SavingsCardReport> => reportsApi.getSavingsCard(userId, query),

  async getLetterhead(): Promise<SchoolUnitLetterhead | null> {
    try {
      const result = await reportsApi.getLetterhead()
      return result ?? null
    } catch {
      return null
    }
  },

  async listAcademicYears(): Promise<AcademicYearRefItem[]> {
    try {
      const result = await reportsApi.listAcademicYears()
      return result ?? []
    } catch {
      return []
    }
  },

  async listSemesters(): Promise<SemesterRefItem[]> {
    try {
      const result = await reportsApi.listSemesters()
      return result ?? []
    } catch {
      return []
    }
  },

  async exportExcel(
    reportType: ReportType,
    query?: ExportReportQuery,
  ): Promise<void> {
    const blob = await reportsApi.exportReport(reportType, query)
    downloadBlob(blob, buildExportFilename(reportType, query))
  },
}
