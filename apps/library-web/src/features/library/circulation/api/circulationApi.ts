import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'
import type {
  BorrowCopyInput,
  ListLoansQuery,
  MarkLostInput,
  ReturnByCodeInput,
  ReturnLoanInput,
} from '../types'

export const circulationApi = {
  listLoans: (query?: ListLoansQuery) =>
    unwrapPage(libraryClient.GET('/library/loans', { params: { query } })),

  borrow: (body: BorrowCopyInput) =>
    unwrap(libraryClient.POST('/library/loans', { body })),

  returnLoan: (id: string, body: ReturnLoanInput) =>
    unwrap(
      libraryClient.POST('/library/loans/{id}/return', {
        params: { path: { id } },
        body,
      }),
    ),

  returnByCode: (body: ReturnByCodeInput) =>
    unwrap(libraryClient.POST('/library/loans/return-by-code', { body })),

  renewLoan: (id: string) =>
    unwrap(
      libraryClient.POST('/library/loans/{id}/renew', {
        params: { path: { id } },
      }),
    ),

  markLost: (id: string, body: MarkLostInput) =>
    unwrap(
      libraryClient.POST('/library/loans/{id}/mark-lost', {
        params: { path: { id } },
        body,
      }),
    ),
}
