import { createApiClient as createAcademicClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient } from '@mts241alikhlash/exam-api'
import type { paths as ExamPaths } from '@mts241alikhlash/exam-api'
import { createApiClient as createIdentityClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import { createApiClient as createStudentClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const examClient = createServiceClient<ExamPaths>(createApiClient)
export const academicClient =
  createServiceClient<AcademicPaths>(createAcademicClient)
export const identityClient =
  createServiceClient<IdentityPaths>(createIdentityClient)
export const studentClient =
  createServiceClient<StudentPaths>(createStudentClient)

export function uploadFormData(file: File): {
  body: { file: string }
  bodySerializer: () => FormData
} {
  const form = new FormData()
  form.append('file', file)
  return { body: { file: file.name }, bodySerializer: () => form }
}

export function uploadFormDataWithFields<
  TFields extends Record<string, string | number | boolean | undefined>,
>(
  file: File,
  fields: TFields,
): {
  body: { file: string } & TFields
  bodySerializer: () => FormData
} {
  const form = new FormData()
  form.append('file', file)
  for (const [key, value] of Object.entries(fields)) {
    if (value !== undefined) {
      form.append(key, String(value))
    }
  }
  return {
    body: { file: file.name, ...fields },
    bodySerializer: () => form,
  }
}

export { ServiceRequestError, unwrap, unwrapBlob, unwrapPage }
