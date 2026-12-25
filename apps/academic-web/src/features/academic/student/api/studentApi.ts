import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import {
  studentClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@/shared/api/clients'
import type {
  CreateStudentWithRelationsPayload,
  ResolveBulkImportConflict,
  StudentExportParams,
  StudentListParams,
  UpdateStudentPayload,
} from '../types'

export const studentApi = {
  list(params?: StudentListParams) {
    return unwrapPage(
      studentClient.GET('/students', {
        params: {
          query: {
            page: params?.page,
            limit: params?.limit,
            search: params?.search || undefined,
            classroomId: params?.classroomId || undefined,
            gradeId: params?.gradeId || undefined,
            sortBy: params?.sortBy,
            sortOrder: params?.sortOrder,
          },
        },
      }),
    )
  },

  getStudent(id: string) {
    return unwrap(
      studentClient.GET('/students/{id}', {
        params: { path: { id } },
      }),
    )
  },

  createWithRelations(body: CreateStudentWithRelationsPayload) {
    return unwrap(studentClient.POST('/students/with-relations', { body }))
  },

  updateStudent(id: string, body: UpdateStudentPayload) {
    return unwrap(
      studentClient.PATCH('/students/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string) {
    return unwrap(
      studentClient.DELETE('/students/{id}', {
        params: { path: { id } },
      }),
    )
  },

  toggleActive(id: string, isActive: boolean) {
    return unwrap(
      studentClient.PATCH('/students/{id}/toggle-active', {
        params: { path: { id }, query: { isActive } },
      }),
    )
  },

  exportStudents(params?: StudentExportParams) {
    return unwrapBlob(
      studentClient.GET('/students/export', {
        params: {
          query: {
            search: params?.search || undefined,
            classroomId: params?.classroomId || undefined,
            gradeId: params?.gradeId || undefined,
            isActive: params?.isActive,
          },
        },
        parseAs: 'blob',
      }),
    )
  },

  getImportTemplate() {
    return unwrapBlob(
      studentClient.GET('/students/import-template', {
        parseAs: 'blob',
      }),
    )
  },

  bulkImport(file: File) {
    return unwrap(
      studentClient.POST('/students/bulk-import', uploadFormData(file)),
    )
  },

  resolveBulkImport(conflicts: ResolveBulkImportConflict[]) {
    return unwrap(
      studentClient.POST('/students/bulk-import/resolve', {
        body: { conflicts },
      }),
    )
  },
}
