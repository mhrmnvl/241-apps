export const queryKeys = {
  accounts: ['finance', 'accounts'] as const,
  accountsActivePosting: ['finance', 'accounts', 'active-posting'] as const,
  accountsOpeningBalance: ['finance', 'accounts', 'opening-balance'] as const,
  bills: ['finance', 'bills'] as const,
  billsDetail: <A>(billId: A) =>
    ['finance', 'bills', 'detail', billId] as const,
  billsList: <A>(params: A) => ['finance', 'bills', params] as const,
  billsPayable: <A>(payerUserId: A) =>
    ['finance', 'bills', 'payable', payerUserId] as const,
  cashAccounts: ['finance', 'cash-accounts'] as const,
  cashAccountsOpeningBalance: [
    'finance',
    'cash-accounts',
    'opening-balance',
  ] as const,
  cashTransfers: <A>(params: A) =>
    ['finance', 'cash-transfers', params] as const,
  categoriesAll: ['finance', 'categories', 'all'] as const,
  dashboard: ['finance', 'dashboard'] as const,
  dashboardList: <A>(params: A) => ['finance', 'dashboard', params] as const,
  deposits: ['finance', 'deposits'] as const,
  depositsDetail: <A>(depositId: A) =>
    ['finance', 'deposits', 'detail', depositId] as const,
  depositsList: <A>(params: A) =>
    ['finance', 'deposits', 'list', params] as const,
  depositsUnremitted: <A>(params: A) =>
    ['finance', 'deposits', 'unremitted', params] as const,
  feeConfigs: ['finance', 'fee-configs'] as const,
  feeConfigsConcessions: ['finance', 'fee-configs', 'concessions'] as const,
  feeConfigsPackages: ['finance', 'fee-configs', 'packages'] as const,
  feeConfigsTypes: ['finance', 'fee-configs', 'types'] as const,
  fundCategories: <A>(fundId: A) =>
    ['finance', 'fund-categories', fundId] as const,
  fundTransfers: <A>(params: A) =>
    ['finance', 'fund-transfers', params] as const,
  funds: ['finance', 'funds'] as const,
  fundsOpeningBalance: ['finance', 'funds', 'opening-balance'] as const,
  journals: <A>(params: A) => ['finance', 'journals', params] as const,
  journalsDetail: <A>(detailId: A) =>
    ['finance', 'journals', 'detail', detailId] as const,
  myFinanceBankAccounts: ['finance', 'my-finance', 'bank-accounts'] as const,
  myFinanceBills: <A>(params: A) =>
    ['finance', 'my-finance', 'bills', params] as const,
  myFinancePayments: <A>(params: A) =>
    ['finance', 'my-finance', 'payments', params] as const,
  myFinanceSavings: <A>(params: A) =>
    ['finance', 'my-finance', 'savings', params] as const,
  myFinanceSummary: ['finance', 'my-finance', 'summary'] as const,
  myFinanceTransferConfirmations: [
    'finance',
    'my-finance',
    'transfer-confirmations',
  ] as const,
  myFinanceTransferConfirmationsList: <A>(params: A) =>
    ['finance', 'my-finance', 'transfer-confirmations', params] as const,
  myFinanceTransferableBills: [
    'finance',
    'my-finance',
    'transferable-bills',
  ] as const,
  payments: <A>(params: A) => ['finance', 'payments', params] as const,
  paymentsByPayer: <A>(payerUserId: A) =>
    ['finance', 'payments', 'by-payer', payerUserId] as const,
  periods: ['finance', 'periods'] as const,
  periodsByYear: <A>(year: A) => ['finance', 'periods', year] as const,
  receipt: <A, B>(queryKeyScope: A, paymentId: B) =>
    ['finance', queryKeyScope, 'receipt', paymentId] as const,
  referencesAcademicYears: ['finance', 'references', 'academic-years'] as const,
  referencesApplicantsAll: [
    'finance',
    'references',
    'applicants',
    'all',
  ] as const,
  referencesClassrooms: ['finance', 'references', 'classrooms'] as const,
  referencesGrades: ['finance', 'references', 'grades'] as const,
  referencesSemesters: ['finance', 'references', 'semesters'] as const,
  referencesStudentsAll: ['finance', 'references', 'students', 'all'] as const,
  reportsActivity: <A>(params: A) =>
    ['finance', 'reports', 'activity', params] as const,
  reportsArrears: <A>(params: A) =>
    ['finance', 'reports', 'arrears', params] as const,
  reportsBalanceSheet: <A>(params: A) =>
    ['finance', 'reports', 'balance-sheet', params] as const,
  reportsBillingRecapBills: <A>(params: A) =>
    ['finance', 'reports', 'billing-recap-bills', params] as const,
  reportsCashFlow: <A>(params: A) =>
    ['finance', 'reports', 'cash-flow', params] as const,
  reportsCashbook: <A>(params: A) =>
    ['finance', 'reports', 'cashbook', params] as const,
  reportsFundCashbook: <A>(params: A) =>
    ['finance', 'reports', 'fund-cashbook', params] as const,
  reportsGeneralLedger: <A>(params: A) =>
    ['finance', 'reports', 'general-ledger', params] as const,
  reportsLetterhead: ['finance', 'reports', 'letterhead'] as const,
  reportsSavingsCard: <A, B>(userId: A, asOfDate: B) =>
    ['finance', 'reports', 'savings-card', userId, asOfDate] as const,
  reportsSavingsRecap: <A>(params: A) =>
    ['finance', 'reports', 'savings-recap', params] as const,
  reportsStudentBills: <A, B>(userId: A, filters: B) =>
    ['finance', 'reports', 'student-bills', userId, filters] as const,
  reportsTrialBalance: <A>(params: A) =>
    ['finance', 'reports', 'trial-balance', params] as const,
  savingsAccounts: <A>(params: A) =>
    ['finance', 'savings', 'accounts', params] as const,
  savingsStudentBalance: <A>(userId: A) =>
    ['finance', 'savings', 'student-balance', userId] as const,
  savingsTransactions: <A, B>(userId: A, params: B) =>
    ['finance', 'savings', 'transactions', userId, params] as const,
  transactions: <A>(params: A) => ['finance', 'transactions', params] as const,
  transactionsApprovals: <A>(params: A) =>
    ['finance', 'transactions', 'approvals', params] as const,
  transferConfirmations: ['finance', 'transfer-confirmations'] as const,
  transferConfirmationsList: <A>(params: A) =>
    ['finance', 'transfer-confirmations', params] as const,
}
