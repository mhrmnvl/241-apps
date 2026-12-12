import type { components } from '@mts241alikhlash/admission-api'
import type { AdmissionDocumentRequirement } from '../shared/types'

export type DocumentTypeDto = components['schemas']['DocumentTypeDto']
export type CreateDocumentTypeRequest =
  components['schemas']['CreateDocumentTypeRequest']
export type UpdateDocumentTypeRequest =
  components['schemas']['UpdateDocumentTypeRequest']

export interface DocumentTypeFormPayload {
  name: string
  requirement: AdmissionDocumentRequirement
  lateDueMonths: number | null
  isActive: boolean
}
