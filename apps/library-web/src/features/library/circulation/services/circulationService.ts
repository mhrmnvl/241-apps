import { catalogApi } from '@/features/library/catalog/api/catalogApi'
import { referencesApi } from '@/shared/api/referencesApi'
import type { SearchBorrowersQuery } from '@/shared/api/referencesApi'
import { circulationApi } from '../api/circulationApi'
import type {
  BorrowCopyInput,
  ListLoansQuery,
  MarkLostInput,
  ReturnByCodeInput,
  ReturnLoanInput,
} from '../types'

export const circulationService = {
  searchBorrowers: (query: SearchBorrowersQuery) =>
    referencesApi.searchBorrowers(query),
  lookupCopy: async (code: string) => {
    const trimmed = code.trim()
    if (!trimmed) return null
    return catalogApi.findCopyByCode(trimmed)
  },
  listLoans: (query?: ListLoansQuery) => circulationApi.listLoans(query),
  borrow: (payload: BorrowCopyInput) => circulationApi.borrow(payload),
  returnLoan: (id: string, payload: ReturnLoanInput) =>
    circulationApi.returnLoan(id, payload),
  returnByCode: (payload: ReturnByCodeInput) =>
    circulationApi.returnByCode(payload),
  renewLoan: (id: string) => circulationApi.renewLoan(id),
  markLost: (id: string, payload: MarkLostInput) =>
    circulationApi.markLost(id, payload),
}
