import { lettersApi } from '../api/lettersApi'
import type { operations } from '@mts241alikhlash/counseling-api'
import type {
  CreateLetterInput,
  LinkEvidenceInput,
  ListLettersQuery,
  UpdateLetterAttachmentInput,
  UpdateLetterInput,
  UploadLetterAttachmentInput,
  VoidLetterInput,
} from '../types'

type ListActivitiesQuery =
  operations['handle_list_activities']['parameters']['query']

export const lettersService = {
  list: (query?: ListLettersQuery) => lettersApi.list(query),
  getById: (id: string) => lettersApi.getById(id),
  create: (body: CreateLetterInput) => lettersApi.create(body),
  update: (id: string, body: UpdateLetterInput) => lettersApi.update(id, body),
  remove: (id: string) => lettersApi.remove(id),
  issue: (id: string) => lettersApi.issue(id),
  voidLetter: (id: string, body: VoidLetterInput) =>
    lettersApi.voidLetter(id, body),
  uploadSignedArchive: (id: string, file: File) =>
    lettersApi.uploadSignedArchive(id, file),
  linkEvidence: (id: string, body: LinkEvidenceInput) =>
    lettersApi.linkEvidence(id, body),
  uploadAttachment: (id: string, input: UploadLetterAttachmentInput) =>
    lettersApi.uploadAttachment(id, input),
  updateAttachment: (
    id: string,
    entryId: string,
    body: UpdateLetterAttachmentInput,
  ) => lettersApi.updateAttachment(id, entryId, body),
  deleteAttachment: (id: string, entryId: string) =>
    lettersApi.deleteAttachment(id, entryId),
  listActivities: (query?: ListActivitiesQuery) =>
    lettersApi.listActivities(query),
  getActivityById: (id: string) => lettersApi.getActivityById(id),
}
