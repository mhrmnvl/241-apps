import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { identityClient } from '../../../clients/identity'
import type { SsoExchangePayload } from '../types'

export const ssoApi = {
  apps: () => unwrap(identityClient.GET('/sso/apps')),

  exchange: (body: SsoExchangePayload) =>
    unwrap(identityClient.POST('/sso/exchange', { body })),
}
