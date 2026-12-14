import type { components, paths } from '@mts241alikhlash/finance-api'

export type DashboardQuery = NonNullable<
  paths['/finance-dashboard']['get']['parameters']['query']
>
export type DashboardResponse = components['schemas']['DashboardResponseDto']
export type DashboardDailyReceipts =
  components['schemas']['DashboardDailyReceiptsDto']
export type DashboardClassActivityRecap =
  components['schemas']['DashboardClassActivityRecapDto']
export type DashboardCashAccount =
  components['schemas']['DashboardCashAccountDto']
export type DashboardFund = components['schemas']['DashboardFundDto']
export type DashboardMonthlyPoint =
  components['schemas']['DashboardMonthlyPointDto']

export type FundItem = components['schemas']['FundDto']
export type CreateFundPayload = components['schemas']['CreateFundRequest']
export type UpdateFundPayload = components['schemas']['UpdateFundRequest']

export type TransactionCategoryItem =
  components['schemas']['TransactionCategoryDto']
export type CreateCategoryPayload =
  components['schemas']['CreateCategoryRequest']
export type UpdateCategoryPayload =
  components['schemas']['UpdateCategoryRequest']

export type AccountItem = components['schemas']['AccountDto']
export type CreateAccountPayload = components['schemas']['CreateAccountRequest']
export type UpdateAccountPayload = components['schemas']['UpdateAccountRequest']

export type CashAccountItem = components['schemas']['CashAccountDto']
export type CreateCashAccountPayload =
  components['schemas']['CreateCashAccountRequest']
export type UpdateCashAccountPayload =
  components['schemas']['UpdateCashAccountRequest']

export type FiscalPeriodItem = components['schemas']['FiscalPeriodDto']
export type ReopenPeriodPayload =
  components['schemas']['ReopenFiscalPeriodRequest']

export type PostOpeningBalancePayload =
  components['schemas']['PostOpeningBalanceRequest']
export type OpeningBalanceLinePayload =
  components['schemas']['OpeningBalanceLineRequest']
export type JournalEntryItem = components['schemas']['JournalEntryDto']
export type JournalLineItem = components['schemas']['JournalLineDto']
export type PostManualJournalPayload =
  components['schemas']['PostManualJournalRequest']
export type JournalLinePayload =
  components['schemas']['ManualJournalLineRequest']
export type ReverseJournalPayload =
  components['schemas']['ReverseJournalRequest']
export type ListJournalsQuery = NonNullable<
  paths['/finance-journals']['get']['parameters']['query']
>

export type CashTransactionItem = components['schemas']['CashTransactionDto']
export type CreateCashTransactionPayload =
  components['schemas']['CreateCashTransactionRequest']
export type UpdateCashTransactionPayload =
  components['schemas']['UpdateCashTransactionRequest']
export type ApproveCashTransactionPayload =
  components['schemas']['ApproveCashTransactionRequest']
export type RejectCashTransactionPayload =
  components['schemas']['RejectCashTransactionRequest']
export type VoidCashTransactionPayload =
  components['schemas']['VoidCashTransactionRequest']
export type ListCashTransactionsQuery = NonNullable<
  paths['/finance-transactions']['get']['parameters']['query']
>

export type CashTransferItem = components['schemas']['CashTransferDto']
export type CreateCashTransferPayload =
  components['schemas']['CreateCashTransferRequest']
export type FundTransferItem = components['schemas']['FundTransferDto']
export type CreateFundTransferPayload =
  components['schemas']['CreateFundTransferRequest']
export type VoidTransferPayload = components['schemas']['VoidTransferRequest']
export type ListTransfersQuery = NonNullable<
  paths['/finance-cash-transfers']['get']['parameters']['query']
>

export type BudgetPlanStatus = components['schemas']['BudgetPlanStatus']
export type BudgetLineInput = components['schemas']['BudgetLineInputDto']
export type BudgetLineItem = components['schemas']['BudgetLineDto']
export type BudgetPlanItem = components['schemas']['BudgetPlanDto']
export type CreateBudgetPlanPayload =
  components['schemas']['CreateBudgetPlanRequest']
export type UpdateBudgetPlanPayload =
  components['schemas']['UpdateBudgetPlanRequest']
export type ListBudgetsQuery = NonNullable<
  paths['/finance-budgets']['get']['parameters']['query']
>
export type BudgetRealizationLineItem =
  components['schemas']['BudgetRealizationLineDto']
export type BudgetRealizationTotals =
  components['schemas']['BudgetRealizationTotalsDto']
export type BudgetRealizationResponse =
  components['schemas']['BudgetRealizationDto']

export type AdmissionPaymentStatus =
  components['schemas']['AdmissionPaymentStatus']
export type AdmissionPaymentIntegrationItem =
  components['schemas']['AdmissionPaymentIntegrationItemDto']
export type PostAdmissionPaymentsPayload =
  components['schemas']['PostAdmissionPaymentsRequest']
export type PostAdmissionPaymentsResult =
  components['schemas']['PostAdmissionPaymentsResponseDto']
export type ListAdmissionPaymentsQuery = NonNullable<
  paths['/finance-integrations/admission-payments']['get']['parameters']['query']
>

export type PayrollRunKind = components['schemas']['PayrollRunKind']
export type PayrollRunIntegrationItem =
  components['schemas']['PayrollRunIntegrationItemDto']
export type PostPayrollRunAllocation =
  components['schemas']['PostPayrollRunAllocationRequest']
export type PostPayrollRunPayload =
  components['schemas']['PostPayrollRunRequest']
export type PostPayrollRunResult =
  components['schemas']['PostPayrollRunResponseDto']
export type ListPayrollRunsQuery = NonNullable<
  paths['/finance-integrations/payroll-runs']['get']['parameters']['query']
>
