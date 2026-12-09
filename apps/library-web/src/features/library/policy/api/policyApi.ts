import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'
import type { BorrowerType, UpdatePolicyInput } from '../types'

export const policyApi = {
  list: () => unwrap(libraryClient.GET('/library/policies')),

  update: (borrowerType: BorrowerType, body: UpdatePolicyInput) =>
    unwrap(
      libraryClient.PATCH('/library/policies/{borrowerType}', {
        params: { path: { borrowerType } },
        body,
      }),
    ),
}
