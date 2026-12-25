import { createApiClient as createAcademicClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient } from '@mts241alikhlash/exam-api'
import type { paths as ExamPaths } from '@mts241alikhlash/exam-api'
import { createApiClient as createEmployeeClient } from '@mts241alikhlash/employee-api'
import type { paths as EmployeePaths } from '@mts241alikhlash/employee-api'
import { createApiClient as createIdentityClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import { createApiClient as createStudentClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import employeeErrors from '@mts241alikhlash/web-shared/errors/employee.json'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import academicErrors from '@mts241alikhlash/web-shared/errors/academic.json'
import examErrors from '@mts241alikhlash/web-shared/errors/exam.json'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const examClient = createServiceClient<ExamPaths>(
  createApiClient,
  examErrors,
)
export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicClient,
  academicErrors,
)
export const employeeClient = createServiceClient<EmployeePaths>(
  createEmployeeClient,
  employeeErrors,
)
export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityClient,
  identityErrors,
)
export const studentClient = createServiceClient<StudentPaths>(
  createStudentClient,
  studentErrors,
)

export { ServiceRequestError, unwrap, unwrapBlob, unwrapPage }
