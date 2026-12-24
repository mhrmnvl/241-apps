import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateEthicsRuleInput,
  ListEthicsRulesQuery,
  UpdateEthicsRuleInput,
} from '../types'

export const ethicsApi = {
  list: (query?: ListEthicsRulesQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-ethics', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-ethics/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateEthicsRuleInput) =>
    unwrap(
      counselingClient.POST('/counseling-ethics', {
        body,
      }),
    ),

  update: (id: string, body: UpdateEthicsRuleInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-ethics/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-ethics/{id}', {
        params: { path: { id } },
      }),
    ),
}
