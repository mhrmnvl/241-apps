import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import {
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { academicClient, examClient } from '@/shared/api/clients'
import type { TemplateFormat, TemplateOptions } from '../types'

export const examBankApi = {
  getScope: () => unwrap(examClient.GET('/exam-questions/scope')),

  getGrades: (query?: { page?: number; limit?: number }) =>
    unwrapPage(academicClient.GET('/grades', { params: { query } })),

  uploadImage: (file: File) =>
    unwrap(examClient.POST('/exam-files', uploadFormData(file))),

  getImage: (id: string) =>
    unwrapBlob(
      examClient.GET('/exam-files/{id}', {
        params: { path: { id } },
        parseAs: 'blob',
      }),
    ),

  downloadTemplate: (format: TemplateFormat, options?: TemplateOptions) =>
    unwrapBlob(
      examClient.GET('/exam-imports/template', {
        params: {
          query: { format, layout: options?.layout, ...options?.counts },
        },
        parseAs: 'blob',
      }),
    ),

  previewImport: (body: { file: File; packageId: string }) =>
    unwrap(
      examClient.POST(
        '/exam-imports/preview',
        uploadFormData(body.file, { packageId: body.packageId }),
      ),
    ),

  importQuestions: (body: {
    file: File
    packageId: string
    confirmDuplicates?: boolean
  }) =>
    unwrap(
      examClient.POST(
        '/exam-imports',
        uploadFormData(body.file, {
          packageId: body.packageId,
          confirmDuplicates: body.confirmDuplicates,
        }),
      ),
    ),
}
