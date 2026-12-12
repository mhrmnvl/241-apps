import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { financeClient } from '@/shared/api/clients'
import type { PostOpeningBalancePayload } from '../../shared/types'

export const journalsApi = {
  postOpeningBalance: (body: PostOpeningBalancePayload) =>
    unwrap(financeClient.POST('/finance-journals/opening-balance', { body })),
}
