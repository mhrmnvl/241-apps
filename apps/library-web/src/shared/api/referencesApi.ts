import type { components, operations } from '@mts241alikhlash/library-api'
import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from './clients'

export type BorrowerSearchItem = components['schemas']['BorrowerSearchItem']
export type SemesterRef = components['schemas']['SemesterRef']
export type ClassroomRef = components['schemas']['ClassroomRef']
export type SearchBorrowersQuery =
  operations['handle_search_borrowers']['parameters']['query']

export const referencesApi = {
  searchBorrowers: (query: SearchBorrowersQuery) =>
    unwrap(
      libraryClient.GET('/library/references/borrowers', {
        params: { query },
      }),
    ),

  listSemesters: () =>
    unwrap(libraryClient.GET('/library/references/semesters')),

  listClassrooms: () =>
    unwrap(libraryClient.GET('/library/references/classrooms')),
}
