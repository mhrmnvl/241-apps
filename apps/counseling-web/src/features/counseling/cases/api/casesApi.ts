import { counselingClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  CreateCaseInput,
  CreateSessionInput,
  ListCasesQuery,
  SyncCaseIncidentsInput,
  UpdateCaseInput,
  UpdateSessionInput,
} from '../types'

export const casesApi = {
  list: (query?: ListCasesQuery) =>
    unwrapPage(
      counselingClient.GET('/counseling-cases', {
        params: { query },
      }),
    ),

  getById: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-cases/{id}', {
        params: { path: { id } },
      }),
    ),

  create: (body: CreateCaseInput) =>
    unwrap(
      counselingClient.POST('/counseling-cases', {
        body,
      }),
    ),

  update: (id: string, body: UpdateCaseInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-cases/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-cases/{id}', {
        params: { path: { id } },
      }),
    ),

  syncIncidents: (id: string, body: SyncCaseIncidentsInput) =>
    unwrap(
      counselingClient.PUT('/counseling-cases/{id}/incidents', {
        params: { path: { id } },
        body,
      }),
    ),

  listSessions: (id: string) =>
    unwrap(
      counselingClient.GET('/counseling-cases/{id}/sessions', {
        params: { path: { id } },
      }),
    ),

  createSession: (id: string, body: CreateSessionInput) =>
    unwrap(
      counselingClient.POST('/counseling-cases/{id}/sessions', {
        params: { path: { id } },
        body,
      }),
    ),

  updateSession: (id: string, sessionId: string, body: UpdateSessionInput) =>
    unwrap(
      counselingClient.PATCH('/counseling-cases/{id}/sessions/{sessionId}', {
        params: { path: { id, sessionId } },
        body,
      }),
    ),

  deleteSession: (id: string, sessionId: string) =>
    unwrap<void>(
      counselingClient.DELETE('/counseling-cases/{id}/sessions/{sessionId}', {
        params: { path: { id, sessionId } },
      }),
    ),
}
