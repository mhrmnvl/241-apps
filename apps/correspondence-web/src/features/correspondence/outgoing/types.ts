import type { components } from '@mts241alikhlash/correspondence-api'
import type {
  DecreeSections,
  LetterLayoutType,
} from '@/features/correspondence/templates/types'
import type { EmployeeTableRow } from './utils/sanitizeLetterHtml'

export type OutgoingLetterMode = components['schemas']['OutgoingLetterMode']
export type CreateOutgoingLetterMode =
  components['schemas']['CreateOutgoingLetterMode']
export type OutgoingLetterStatus = components['schemas']['OutgoingLetterStatus']
export type OutgoingLetterSortField =
  components['schemas']['OutgoingLetterSortBy']
export type SnapshotAssetSlot = components['schemas']['SnapshotAssetSlot']

export type OutgoingLetter = components['schemas']['OutgoingLetter']
export type OutgoingLetterPaginationMeta =
  components['schemas']['PaginationMeta']
export type LetterheadSnapshot = components['schemas']['LetterheadSnapshot']
export type SignerSnapshot = components['schemas']['SignerSnapshot']
export type CreateOutgoingLetterPayload =
  components['schemas']['CreateOutgoingLetterInput']
export type ReserveOutgoingLetterPayload =
  components['schemas']['ReserveOutgoingLetterInput']
export type UpdateOutgoingLetterPayload =
  components['schemas']['UpdateOutgoingLetterInput']
export type VoidOutgoingLetterPayload =
  components['schemas']['VoidOutgoingLetterInput']

export type LookupContext = components['schemas']['LookupContext']
export type StudentLookupItem = components['schemas']['StudentLookupItem']
export type EmployeeLookupItem = components['schemas']['EmployeeLookupItem']
export type LookupMeta = components['schemas']['LookupMeta']

export type DirectoryLookupMode = 'STUDENT' | 'EMPLOYEE' | 'EMPLOYEES_MULTI'

export interface ListOutgoingLettersQuery {
  page?: number
  limit?: number
  year?: number
  categoryId?: string
  status?: OutgoingLetterStatus
  search?: string
  sortBy?: OutgoingLetterSortField
  sortOrder?: 'asc' | 'desc'
}

export interface LookupListResult<T> {
  items: T[]
  degraded: boolean
}

export interface CreateExternalResult {
  letter: OutgoingLetter
  uploadError: Error | null
}

export interface LetterPrintLetterhead {
  arabicInstitutionName: string
  institutionTitle: string
  addressLines: string
  phone?: string | null
  email?: string | null
  accreditationBar?: string | null
  closingMottoArabic?: string | null
}

export interface LetterPrintSigner {
  name: string
  title: string
  nip?: string | null
}

export interface LetterPrintAssetUrls {
  logoUrl?: string | null
  stampUrl?: string | null
  basmalahUrl?: string | null
  signatureUrl?: string | null
}

export interface DirectoryStudentPayload {
  entityId: string
  entityType: 'STUDENT'
  placeholders: Record<string, string>
  summary: string
}

export interface DirectoryEmployeePayload {
  entityId: string
  entityType: 'EMPLOYEE'
  placeholders: Record<string, string>
  summary: string
}

export interface DirectoryEmployeesTablePayload {
  rows: EmployeeTableRow[]
  tableHtml: string
  summary: string
}

export interface SelectedEmployeeEntry {
  item: EmployeeLookupItem
  role: string
}

export type MetadataTextField =
  'city' | 'subject' | 'recipientSummary' | 'attachmentLabel'

export type MetadataToggleField =
  | 'showRecipientBlock'
  | 'showBasmalah'
  | 'showHijriDate'
  | 'showClosingMotto'
  | 'hasAppendix'

export interface OutgoingEditorForm {
  categoryId: string
  templateId: string
  mode: CreateOutgoingLetterMode
  layoutType: LetterLayoutType
  letterDate: string
  hijriDateText: string
  hijriCustomized: boolean
  city: string
  subject: string
  recipientSummary: string
  attachmentLabel: string
  showRecipientBlock: boolean
  recipientHtml: string
  showBasmalah: boolean
  showHijriDate: boolean
  showClosingMotto: boolean
  bodyHtml: string
  decreeSections: DecreeSections
  hasAppendix: boolean
  appendixTitle: string
  appendixHtml: string
  signerId: string | null
  useDigitalSignature: boolean
  useDigitalStamp: boolean
  subjectEntityType: string | null
  subjectEntityId: string | null
  notes: string
}
