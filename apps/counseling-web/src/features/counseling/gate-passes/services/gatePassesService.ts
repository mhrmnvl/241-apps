import { gatePassesApi } from '../api/gatePassesApi'
import type {
  CreateGatePassInput,
  ListGatePassesQuery,
  UpdateGatePassInput,
} from '../types'

export const gatePassesService = {
  list: (query?: ListGatePassesQuery) => gatePassesApi.list(query),
  getById: (id: string) => gatePassesApi.getById(id),
  create: (body: CreateGatePassInput) => gatePassesApi.create(body),
  update: (id: string, body: UpdateGatePassInput) =>
    gatePassesApi.update(id, body),
  remove: (id: string) => gatePassesApi.remove(id),
}
