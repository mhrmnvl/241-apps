import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type {
  ListClassroomsQuery,
  SearchApplicantsQuery,
  SearchStudentsQuery,
} from '../types'

export const referencesApi = {
  listAcademicYears: () =>
    unwrap(financeClient.GET('/finance-references/academic-years')),

  listSemesters: () =>
    unwrap(financeClient.GET('/finance-references/semesters')),

  listGrades: () => unwrap(financeClient.GET('/finance-references/grades')),

  listClassrooms: (query?: ListClassroomsQuery) =>
    unwrap(
      financeClient.GET('/finance-references/classrooms', {
        params: { query },
      }),
    ),

  searchStudents: (query?: SearchStudentsQuery) =>
    unwrap(
      financeClient.GET('/finance-references/students', { params: { query } }),
    ),

  searchApplicants: (query?: SearchApplicantsQuery) =>
    unwrap(
      financeClient.GET('/finance-references/applicants', {
        params: { query },
      }),
    ),
}
