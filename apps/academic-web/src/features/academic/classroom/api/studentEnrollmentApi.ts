import { studentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  BulkCreateEnrollmentPayload,
  BulkCreateEnrollmentResult,
  BulkTransferEnrollmentPayload,
  BulkTransferEnrollmentResult,
  ClassroomEnrollment,
  DropEnrollmentPayload,
  EnrollmentStatus,
  TransferEnrollmentPayload,
} from '../types'

export const studentEnrollmentApi = {
  list: (params?: {
    studentId?: string
    classroomId?: string
    semesterId?: string
    academicYearId?: string
    status?: EnrollmentStatus
  }): Promise<ClassroomEnrollment[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<ClassroomEnrollment>(
        studentClient.GET('/student-enrollments', {
          params: {
            query: {
              page,
              limit,
              ...(params?.studentId ? { studentId: params.studentId } : {}),
              ...(params?.classroomId
                ? { classroomId: params.classroomId }
                : {}),
              ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
              ...(params?.academicYearId
                ? { academicYearId: params.academicYearId }
                : {}),
              ...(params?.status ? { status: params.status } : {}),
            },
          },
        }),
      ),
    ),

  bulkCreate: (
    body: BulkCreateEnrollmentPayload,
  ): Promise<BulkCreateEnrollmentResult> =>
    unwrap<BulkCreateEnrollmentResult>(
      studentClient.POST('/student-enrollments/bulk', { body }),
    ),

  transfer: (
    id: string,
    body: TransferEnrollmentPayload,
  ): Promise<ClassroomEnrollment> =>
    unwrap<ClassroomEnrollment>(
      studentClient.PATCH('/student-enrollments/{id}/transfer', {
        params: { path: { id } },
        body,
      }),
    ),

  bulkTransfer: (
    body: BulkTransferEnrollmentPayload,
  ): Promise<BulkTransferEnrollmentResult> =>
    unwrap<BulkTransferEnrollmentResult>(
      studentClient.POST('/student-enrollments/bulk-transfer', { body }),
    ),

  drop: (
    id: string,
    body: DropEnrollmentPayload,
  ): Promise<ClassroomEnrollment> =>
    unwrap<ClassroomEnrollment>(
      studentClient.PATCH('/student-enrollments/{id}/drop', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      studentClient.DELETE('/student-enrollments/{id}', {
        params: { path: { id } },
      }),
    ),
}
