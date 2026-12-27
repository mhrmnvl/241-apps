import {
  libraryClient,
  studentClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'
import type {
  BulkGraduatePayload,
  BulkGraduationResult,
  CreateStudentGraduationPayload,
  GraduationCandidateList,
  GraduationHold,
  LibraryClearance,
  StudentGraduation,
  StudentGraduationListParams,
  UpdateStudentGraduationPayload,
} from '../types'

export const studentGraduationApi = {
  libraryClearance(classroomId: string) {
    return unwrap<LibraryClearance>(
      libraryClient.GET('/library/clearance/classrooms/{classroomId}', {
        params: { path: { classroomId } },
      }),
    )
  },

  list(params?: StudentGraduationListParams) {
    return unwrapPage<StudentGraduation>(
      studentClient.GET('/student-graduations', {
        params: {
          query: {
            page: params?.page,
            limit: params?.limit,
            academicYearId: params?.academicYearId || undefined,
            search: params?.search || undefined,
          },
        },
      }),
    )
  },

  create(body: CreateStudentGraduationPayload) {
    return unwrap<StudentGraduation>(
      studentClient.POST('/student-graduations', { body }),
    )
  },

  update(id: string, body: UpdateStudentGraduationPayload) {
    return unwrap<StudentGraduation>(
      studentClient.PATCH('/student-graduations/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string) {
    return unwrap<void>(
      studentClient.DELETE('/student-graduations/{id}', {
        params: { path: { id } },
      }),
    )
  },

  candidates() {
    return unwrap<GraduationCandidateList>(
      studentClient.GET('/student-graduations/candidates'),
    )
  },

  holds(academicYearId?: string) {
    return unwrap<GraduationHold[]>(
      studentClient.GET('/student-graduations/holds', {
        params: { query: { academicYearId: academicYearId || undefined } },
      }),
    )
  },

  bulkGraduate(body: BulkGraduatePayload) {
    return unwrap<BulkGraduationResult>(
      studentClient.POST('/student-graduations/bulk', { body }),
    )
  },
}
