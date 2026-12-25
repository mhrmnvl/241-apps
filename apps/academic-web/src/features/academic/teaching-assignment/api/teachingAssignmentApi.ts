import { academicClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateTeachingAssignmentPayload,
  CreateTeachingAssignmentsResult,
  TeachingAssignment,
  TeachingAssignmentQueryParams,
  UpdateTeachingAssignmentPayload,
} from '../types'

export const teachingAssignmentApi = {
  listPage: (params?: TeachingAssignmentQueryParams) =>
    unwrapPage<TeachingAssignment>(
      academicClient.GET('/teaching-assignments', {
        params: {
          query: {
            ...(params?.search ? { search: params.search } : {}),
            ...(params?.page ? { page: params.page } : {}),
            ...(params?.limit ? { limit: params.limit } : {}),
            ...(params?.classroomId ? { classroomId: params.classroomId } : {}),
            ...(params?.subjectId ? { subjectId: params.subjectId } : {}),
            ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
            ...(params?.employeeId ? { employeeId: params.employeeId } : {}),
          },
        },
      }),
    ),

  listMinePage: (params?: TeachingAssignmentQueryParams) =>
    unwrapPage<TeachingAssignment>(
      academicClient.GET('/teaching-assignments/me', {
        params: {
          query: {
            ...(params?.page ? { page: params.page } : {}),
            ...(params?.limit ? { limit: params.limit } : {}),
            ...(params?.classroomId ? { classroomId: params.classroomId } : {}),
            ...(params?.subjectId ? { subjectId: params.subjectId } : {}),
            ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
          },
        },
      }),
    ),

  create: (
    body: CreateTeachingAssignmentPayload,
  ): Promise<CreateTeachingAssignmentsResult> =>
    unwrap<CreateTeachingAssignmentsResult>(
      academicClient.POST('/teaching-assignments', { body }),
    ),

  update: (
    id: string,
    body: UpdateTeachingAssignmentPayload,
  ): Promise<TeachingAssignment> =>
    unwrap<TeachingAssignment>(
      academicClient.PATCH('/teaching-assignments/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/teaching-assignments/{id}', {
        params: { path: { id } },
      }),
    ),
}
