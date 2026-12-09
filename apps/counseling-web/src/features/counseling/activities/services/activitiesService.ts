import { activitiesApi } from '../api/activitiesApi'
import type {
  CreateActivityInput,
  ListActivitiesQuery,
  UpdateActivityInput,
  UploadActivityDocumentInput,
} from '../types'

export const activitiesService = {
  list: (query?: ListActivitiesQuery) => activitiesApi.list(query),
  getById: (id: string) => activitiesApi.getById(id),
  create: (body: CreateActivityInput) => activitiesApi.create(body),
  update: (id: string, body: UpdateActivityInput) =>
    activitiesApi.update(id, body),
  remove: (id: string) => activitiesApi.remove(id),
  uploadDocument: (id: string, input: UploadActivityDocumentInput) =>
    activitiesApi.uploadDocument(id, input),
  deleteDocument: (id: string, docId: string) =>
    activitiesApi.deleteDocument(id, docId),
}
