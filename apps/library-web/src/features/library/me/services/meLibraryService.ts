import { meLibraryApi } from '../api/meLibraryApi'
import type { MyFinesQuery, MyLoansQuery } from '../types'

export const meLibraryService = {
  listMyLoans: (query?: MyLoansQuery) => meLibraryApi.listMyLoans(query),
  listMyFines: (query?: MyFinesQuery) => meLibraryApi.listMyFines(query),
}
