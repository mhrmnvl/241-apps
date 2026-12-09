import { casesApi } from '../api/casesApi'
import type {
  CreateCaseInput,
  CreateSessionInput,
  ListCasesQuery,
  SyncCaseIncidentsInput,
  UpdateCaseInput,
  UpdateSessionInput,
} from '../types'

export const casesService = {
  list: (query?: ListCasesQuery) => casesApi.list(query),
  getById: (id: string) => casesApi.getById(id),
  create: (body: CreateCaseInput) => casesApi.create(body),
  update: (id: string, body: UpdateCaseInput) => casesApi.update(id, body),
  remove: (id: string) => casesApi.remove(id),
  syncIncidents: (id: string, body: SyncCaseIncidentsInput) =>
    casesApi.syncIncidents(id, body),
  listSessions: (id: string) => casesApi.listSessions(id),
  createSession: (id: string, body: CreateSessionInput) =>
    casesApi.createSession(id, body),
  updateSession: (id: string, sessionId: string, body: UpdateSessionInput) =>
    casesApi.updateSession(id, sessionId, body),
  deleteSession: (id: string, sessionId: string) =>
    casesApi.deleteSession(id, sessionId),
}
