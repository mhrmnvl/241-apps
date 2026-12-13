import { createApiClient as createAcademicApiClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createHrApiClient } from '@mts241alikhlash/hr-api'
import type { paths as HrPaths } from '@mts241alikhlash/hr-api'
import { createApiClient as createStudentApiClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicApiClient,
)

export const studentClient = createServiceClient<StudentPaths>(
  createStudentApiClient,
)

export const hrClient = createServiceClient<HrPaths>(createHrApiClient)

export function uploadFormData(file: File): {
  body: { file: string }
  bodySerializer: () => FormData
} {
  const form = new FormData()
  form.append('file', file)
  return { body: { file: file.name }, bodySerializer: () => form }
}

export { unwrap, unwrapBlob, unwrapPage }
