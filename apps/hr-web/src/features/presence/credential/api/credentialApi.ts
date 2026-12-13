import { presenceClient, unwrap, unwrapPage } from '@/shared/api/clients'
import { clampPageLimit } from '@/shared/table'
import type {
  Credential,
  CredentialStatusResult,
  CredentialWithCode,
  IssueCredentialInput,
  RevokeCredentialInput,
} from '../types'

export const credentialApi = {
  list(params: { page?: number; limit?: number; search?: string }) {
    return unwrapPage<Credential>(
      presenceClient.GET('/presence/credentials', {
        params: {
          query: {
            page: params.page ?? 1,
            limit: clampPageLimit(params.limit ?? 10),
            search: params.search?.trim() || undefined,
          },
        },
      }),
    )
  },

  printBatch(userIds: string[]): Promise<CredentialWithCode[]> {
    return unwrap(
      presenceClient.GET('/presence/credentials/print', {
        params: {
          query: {
            userIds: userIds.join(','),
          },
        },
      }),
    )
  },

  issue(body: IssueCredentialInput): Promise<CredentialWithCode> {
    return unwrap(presenceClient.POST('/presence/credentials', { body }))
  },

  revoke(
    id: string,
    body: RevokeCredentialInput,
  ): Promise<CredentialStatusResult> {
    return unwrap(
      presenceClient.POST('/presence/credentials/{id}/revoke', {
        params: { path: { id } },
        body,
      }),
    )
  },
}
