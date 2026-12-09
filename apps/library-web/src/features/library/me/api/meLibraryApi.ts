import { unwrapPage } from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'
import type { MyFinesQuery, MyLoansQuery } from '../types'

export const meLibraryApi = {
  listMyLoans: (query?: MyLoansQuery) =>
    unwrapPage(libraryClient.GET('/me/library/loans', { params: { query } })),

  listMyFines: (query?: MyFinesQuery) =>
    unwrapPage(libraryClient.GET('/me/library/fines', { params: { query } })),
}
