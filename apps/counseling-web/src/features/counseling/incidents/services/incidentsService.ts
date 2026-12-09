import { incidentsApi } from '../api/incidentsApi'
import type {
  CreateIncidentInput,
  ListIncidentsQuery,
  UpdateIncidentInput,
  UploadEvidenceInput,
} from '../types'

export const incidentsService = {
  list: (query?: ListIncidentsQuery) => incidentsApi.list(query),
  getById: (id: string) => incidentsApi.getById(id),
  create: (body: CreateIncidentInput) => incidentsApi.create(body),
  update: (id: string, body: UpdateIncidentInput) =>
    incidentsApi.update(id, body),
  remove: (id: string) => incidentsApi.remove(id),
  uploadEvidence: (id: string, input: UploadEvidenceInput) =>
    incidentsApi.uploadEvidence(id, input),
  deleteEvidence: (id: string, evidenceId: string) =>
    incidentsApi.deleteEvidence(id, evidenceId),
}
