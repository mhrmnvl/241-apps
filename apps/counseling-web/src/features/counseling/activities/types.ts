import type { components, operations } from '@mts241alikhlash/counseling-api'

export type Activity = components['schemas']['ActivityDto']
export type ActivityDetail = components['schemas']['ActivityDetailDto']
export type ActivityCategory = components['schemas']['ActivityCategory']
export type ActivityStatus = components['schemas']['ActivityStatus']
export type ActivitySortBy = components['schemas']['ActivitySortBy']
export type ActivityDocType = components['schemas']['ActivityDocType']
export type ActivityDocument = components['schemas']['ActivityDocumentDto']
export type ActivityLinkedLetter =
  components['schemas']['ActivityLinkedLetterDto']
export type CreateActivityInput = components['schemas']['CreateActivityInput']
export type UpdateActivityInput = components['schemas']['UpdateActivityInput']
export type ListActivitiesQuery =
  operations['handle_list_activities']['parameters']['query']

export interface UploadActivityDocumentInput {
  file: File
  docType: ActivityDocType
  title: string
  notes?: string
  sortOrder?: number
}
