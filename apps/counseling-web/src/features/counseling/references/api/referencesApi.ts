import { counselingClient, unwrap } from '@/shared/api/clients'
import type { SearchStudentsQuery } from '../types'

export const referencesApi = {
  searchStudents: (query?: SearchStudentsQuery) =>
    unwrap(
      counselingClient.GET('/counseling-references/students', {
        params: { query },
      }),
    ),

  getStudentContext: (studentId: string) =>
    unwrap(
      counselingClient.GET(
        '/counseling-references/students/{studentId}/context',
        {
          params: { path: { studentId } },
        },
      ),
    ),

  listSemesters: () =>
    unwrap(counselingClient.GET('/counseling-references/semesters')),

  listClassrooms: () =>
    unwrap(counselingClient.GET('/counseling-references/classrooms')),

  listEmployees: () =>
    unwrap(counselingClient.GET('/counseling-references/employees')),

  getSchoolProfile: () =>
    unwrap(counselingClient.GET('/counseling-references/school-profile')),
}
