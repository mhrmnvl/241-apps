import { createApiClient as createAcademicClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createAssessmentClient } from '@mts241alikhlash/assessment-api'
import type { paths as AssessmentPaths } from '@mts241alikhlash/assessment-api'
import { createApiClient as createEmployeeClient } from '@mts241alikhlash/employee-api'
import type { paths as EmployeePaths } from '@mts241alikhlash/employee-api'
import { createApiClient as createStudentClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import employeeErrors from '@mts241alikhlash/web-shared/errors/employee.json'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import assessmentErrors from '@mts241alikhlash/web-shared/errors/assessment.json'
import academicErrors from '@mts241alikhlash/web-shared/errors/academic.json'
import {
  ServiceRequestError,
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const assessmentClient = createServiceClient<AssessmentPaths>(
  createAssessmentClient,
  assessmentErrors,
)
export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicClient,
  academicErrors,
)
export const employeeClient = createServiceClient<EmployeePaths>(
  createEmployeeClient,
  employeeErrors,
)
export const studentClient = createServiceClient<StudentPaths>(
  createStudentClient,
  studentErrors,
)

export { ServiceRequestError, unwrap, unwrapBlob, unwrapPage }
