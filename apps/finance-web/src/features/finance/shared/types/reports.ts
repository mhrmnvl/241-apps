import type { components, paths } from '@mts241alikhlash/finance-api'
import type { components as IdentityComponents } from '@mts241alikhlash/identity-api'

export type CashbookReport = components['schemas']['CashbookReportResponseDto']
export type CashbookEntry = components['schemas']['CashbookEntryDto']
export type CashbookQuery = NonNullable<
  paths['/finance-reports/cashbook']['get']['parameters']['query']
>
export type FundCashbookReport =
  components['schemas']['FundCashbookReportResponseDto']
export type FundCashbookCategoryBreakdown =
  components['schemas']['FundCashbookCategoryBreakdownDto']
export type FundCashbookQuery = NonNullable<
  paths['/finance-reports/fund-cashbook']['get']['parameters']['query']
>
export type GeneralLedgerReport =
  components['schemas']['GeneralLedgerReportResponseDto']
export type GeneralLedgerAccount =
  components['schemas']['GeneralLedgerAccountDto']
export type GeneralLedgerEntry = components['schemas']['GeneralLedgerEntryDto']
export type GeneralLedgerQuery = NonNullable<
  paths['/finance-reports/general-ledger']['get']['parameters']['query']
>
export type TrialBalanceReport =
  components['schemas']['TrialBalanceReportResponseDto']
export type TrialBalanceRow = components['schemas']['TrialBalanceRowDto']
export type TrialBalanceQuery = NonNullable<
  paths['/finance-reports/trial-balance']['get']['parameters']['query']
>
export type ActivityReport = components['schemas']['ActivityReportResponseDto']
export type ActivityQuery = NonNullable<
  paths['/finance-reports/activity']['get']['parameters']['query']
>
export type BalanceSheetReport =
  components['schemas']['BalanceSheetReportResponseDto']
export type BalanceSheetQuery = NonNullable<
  paths['/finance-reports/balance-sheet']['get']['parameters']['query']
>
export type CashFlowReport = components['schemas']['CashFlowReportResponseDto']
export type CashFlowItem = components['schemas']['CashFlowItemDto']
export type CashFlowQuery = NonNullable<
  paths['/finance-reports/cash-flow']['get']['parameters']['query']
>
export type Isak35AccountRow = components['schemas']['Isak35AccountRowDto']
export type TriColumnAmount = components['schemas']['TriColumnAmountDto']
export type ReportType = components['schemas']['ReportType']
export type ExportReportQuery = NonNullable<
  paths['/finance-reports/{reportType}/export']['get']['parameters']['query']
>

export type SchoolUnitLetterhead =
  IdentityComponents['schemas']['SchoolUnitLetterheadResponseDto']
export type AcademicYearRefItem = components['schemas']['AcademicYearRefDto']
export type SemesterRefItem = components['schemas']['SemesterRef']
export type GradeRefItem = components['schemas']['GradeRef']
export type ClassroomRefItem = components['schemas']['ClassroomRef']
export type ListClassroomsQuery = NonNullable<
  paths['/finance-references/classrooms']['get']['parameters']['query']
>
export type StudentRefItem = components['schemas']['StudentLookupRef']
export type SearchStudentsQuery = NonNullable<
  paths['/finance-references/students']['get']['parameters']['query']
>
export type ApplicantRefItem = components['schemas']['AdmissionApplicationRef']
export type SearchApplicantsQuery = NonNullable<
  paths['/finance-references/applicants']['get']['parameters']['query']
>

export type ArrearsPayerItem = components['schemas']['ArrearsPayerItemDto']
export type ArrearsStudentStatus = NonNullable<
  ArrearsPayerItem['studentStatus']
>
export type ArrearsReportTotals =
  components['schemas']['ArrearsReportTotalsDto']
export type ArrearsReport = components['schemas']['ArrearsReportResponseDto']
export type ArrearsReportQuery = NonNullable<
  paths['/finance-reports/arrears']['get']['parameters']['query']
>

export type StudentLedgerBill = components['schemas']['StudentLedgerBillDto']
export type StudentBillsSummary =
  components['schemas']['StudentBillsSummaryDto']
export type StudentBillsPaymentsSummary =
  components['schemas']['StudentBillsPaymentsSummaryDto']
export type StudentBillsReport =
  components['schemas']['StudentBillsReportResponseDto']
export type StudentBillsReportQuery = NonNullable<
  paths['/finance-reports/student-bills/{userId}']['get']['parameters']['query']
>

export type SavingsRecapItem = components['schemas']['SavingsRecapItemDto']
export type SavingsRecapTotals = components['schemas']['SavingsRecapTotalsDto']
export type SavingsRecapReport =
  components['schemas']['SavingsRecapReportResponseDto']
export type SavingsRecapReportQuery = NonNullable<
  paths['/finance-reports/savings-recap']['get']['parameters']['query']
>

export type SavingsCardReport =
  components['schemas']['SavingsCardReportResponseDto']
export type SavingsCardReportQuery = NonNullable<
  paths['/finance-reports/savings-card/{userId}']['get']['parameters']['query']
>
