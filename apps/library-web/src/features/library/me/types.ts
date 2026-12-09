import type { components, operations } from '@mts241alikhlash/library-api'

export type MyBookLoan = components['schemas']['BookLoan']
export type MyLoanFine = components['schemas']['LoanFine']
export type MyLoanStatus = components['schemas']['LoanStatus']
export type MyFineStatus = components['schemas']['FineStatus']
export type MyLoansQuery = NonNullable<
  operations['handle_my_loans']['parameters']['query']
>
export type MyFinesQuery = NonNullable<
  operations['handle_my_fines']['parameters']['query']
>
