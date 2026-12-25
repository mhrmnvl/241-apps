import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { referencesApi } from '../api/referencesApi'
import type {
  AcademicYearRefItem,
  ApplicantRefItem,
  ClassroomRefItem,
  GradeRefItem,
  ListClassroomsQuery,
  SemesterRefItem,
  StudentRefItem,
} from '../types'

export const referencesService = {
  async listAcademicYears(): Promise<AcademicYearRefItem[]> {
    return (await referencesApi.listAcademicYears()) ?? []
  },

  async listSemesters(): Promise<SemesterRefItem[]> {
    return (await referencesApi.listSemesters()) ?? []
  },

  async listGrades(): Promise<GradeRefItem[]> {
    return (await referencesApi.listGrades()) ?? []
  },

  async listClassrooms(
    query?: ListClassroomsQuery,
  ): Promise<ClassroomRefItem[]> {
    return (await referencesApi.listClassrooms(query)) ?? []
  },

  searchStudents: (): Promise<StudentRefItem[]> =>
    fetchAllPages((page, limit) =>
      referencesApi.searchStudents({ page, limit }),
    ),

  searchApplicants: (): Promise<ApplicantRefItem[]> =>
    fetchAllPages((page, limit) =>
      referencesApi.searchApplicants({ page, limit }),
    ),
}
