import { createApiClient as createAcademicApiClient } from '@mts241alikhlash/academic-api'
import type { paths as AcademicPaths } from '@mts241alikhlash/academic-api'
import { createApiClient as createEmployeeApiClient } from '@mts241alikhlash/employee-api'
import type { paths as EmployeePaths } from '@mts241alikhlash/employee-api'
import { createApiClient as createLibraryApiClient } from '@mts241alikhlash/library-api'
import type { paths as LibraryPaths } from '@mts241alikhlash/library-api'
import { createApiClient as createStudentApiClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import libraryErrors from '@mts241alikhlash/web-shared/errors/library.json'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import employeeErrors from '@mts241alikhlash/web-shared/errors/employee.json'
import academicErrors from '@mts241alikhlash/web-shared/errors/academic.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const academicClient = createServiceClient<AcademicPaths>(
  createAcademicApiClient,
  academicErrors,
)

export const studentClient = createServiceClient<StudentPaths>(
  createStudentApiClient,
  studentErrors,
)

export const employeeClient = createServiceClient<EmployeePaths>(
  createEmployeeApiClient,
  employeeErrors,
)

export const libraryClient = createServiceClient<LibraryPaths>(
  createLibraryApiClient,
  libraryErrors,
)

export { unwrap, unwrapBlob, unwrapPage }
