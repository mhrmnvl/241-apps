import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateGatePassInput,
  ListGatePassesQuery,
  UpdateGatePassInput,
} from '../types'

export const gatePassesApi = {
  list: (query?: ListGatePassesQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-gate-passes', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-gate-passes/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateGatePassInput) =>
    unwrap(
      counselingClient.POST('/counseling-gate-passes', {
        body,
      }),
    ),

  update: (id: string, body: UpdateGatePassInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-gate-passes/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-gate-passes/{id}', {
        params: { path: { id } },
      }),
    ),
}
