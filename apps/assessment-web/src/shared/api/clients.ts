import { createApiClient as createAcademicClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createAssessmentClient } from '@mts241alikhlash/assessment-api'
import type { paths as AssessmentPaths } from '@mts241alikhlash/assessment-api'
import { createApiClient as createStudentClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const assessmentClient = createServiceClient<AssessmentPaths>(
  createAssessmentClient,
)
export const academicClient =
  createServiceClient<AcademicPaths>(createAcademicClient)
export const studentClient =
  createServiceClient<StudentPaths>(createStudentClient)

export { ServiceRequestError, unwrap, unwrapBlob, unwrapPage }
