import { referencesApi } from '../api/referencesApi'
import type {
  AcademicYearRefItem,
  ApplicantRefItem,
  ClassroomRefItem,
  GradeRefItem,
  ListClassroomsQuery,
  SearchApplicantsQuery,
  SearchStudentsQuery,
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

  async searchStudents(query?: SearchStudentsQuery): Promise<StudentRefItem[]> {
    return (await referencesApi.searchStudents(query)) ?? []
  },

  async searchApplicants(
    query?: SearchApplicantsQuery,
  ): Promise<ApplicantRefItem[]> {
    return (await referencesApi.searchApplicants(query)) ?? []
  },
}
