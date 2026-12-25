import { createApiClient as createEmployeeApiClient } from '@mts241alikhlash/employee-api'
import type { paths as EmployeePaths } from '@mts241alikhlash/employee-api'
import { createApiClient as createPresenceApiClient } from '@mts241alikhlash/presence-api'
import type { paths as PresencePaths } from '@mts241alikhlash/presence-api'
import { createApiClient as createStudentApiClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import presenceErrors from '@mts241alikhlash/web-shared/errors/presence.json'
import employeeErrors from '@mts241alikhlash/web-shared/errors/employee.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const employeeClient = createServiceClient<EmployeePaths>(
  createEmployeeApiClient,
  employeeErrors,
)

export const presenceClient = createServiceClient<PresencePaths>(
  createPresenceApiClient,
  presenceErrors,
)

export const studentClient = createServiceClient<StudentPaths>(
  createStudentApiClient,
  studentErrors,
)

export { unwrap, unwrapBlob, unwrapPage }
