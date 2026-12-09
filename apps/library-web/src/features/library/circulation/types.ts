import type { components, operations } from '@mts241alikhlash/library-api'

export type BookLoan = components['schemas']['BookLoan']
export type LoanStatus = components['schemas']['LoanStatus']
export type LoanSortBy = components['schemas']['LoanSortBy']
export type BorrowerType = components['schemas']['BorrowerType']
export type ReturnCondition = components['schemas']['ReturnCondition']
export type BorrowCopyInput = components['schemas']['BorrowCopyInput']
export type ReturnLoanInput = components['schemas']['ReturnLoanInput']
export type ReturnByCodeInput = components['schemas']['ReturnByCodeInput']
export type MarkLostInput = components['schemas']['MarkLostInput']
export type LoanSettlement = components['schemas']['LoanSettlement']
export type ListLoansQuery = NonNullable<
  operations['handle_list_loans']['parameters']['query']
>
