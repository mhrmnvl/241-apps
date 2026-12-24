import { createApiClient as createHrApiClient } from '@mts241alikhlash/hr-api'
import type { paths as HrPaths } from '@mts241alikhlash/hr-api'
import { createApiClient as createPresenceApiClient } from '@mts241alikhlash/presence-api'
import type { paths as PresencePaths } from '@mts241alikhlash/presence-api'
import { createApiClient as createStudentApiClient } from '@mts241alikhlash/student-api'
import type { paths as StudentPaths } from '@mts241alikhlash/student-api'
import studentErrors from '@mts241alikhlash/web-shared/errors/student.json'
import presenceErrors from '@mts241alikhlash/web-shared/errors/presence.json'
import hrErrors from '@mts241alikhlash/web-shared/errors/hr.json'
import {
  createServiceClient,
  unwrap,
  unwrapBlob,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'

export const hrClient = createServiceClient<HrPaths>(
  createHrApiClient,
  hrErrors,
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
