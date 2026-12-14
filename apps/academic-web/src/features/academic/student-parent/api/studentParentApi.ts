import { studentClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateStudentParentPayload,
  StudentParentListParams,
  UpdateStudentParentPayload,
} from '../types'

export const studentParentApi = {
  list(params?: StudentParentListParams) {
    return unwrapPage(
      studentClient.GET('/student-parents', {
        params: {
          query: {
            page: params?.page,
            limit: params?.limit,
            search: params?.search || undefined,
            relation: params?.relation,
            isPrimary: params?.isPrimary,
          },
        },
      }),
    )
  },

  create(body: CreateStudentParentPayload) {
    return unwrap(studentClient.POST('/student-parents', { body }))
  },

  update(id: string, body: UpdateStudentParentPayload) {
    return unwrap(
      studentClient.PATCH('/student-parents/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string) {
    return unwrap(
      studentClient.DELETE('/student-parents/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
