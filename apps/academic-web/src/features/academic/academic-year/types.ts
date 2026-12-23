import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'

export type AcademicYear = components['schemas']['AcademicYearDto']
export type CreateAcademicYearPayload =
  components['schemas']['CreateAcademicYearInput']
export type UpdateAcademicYearPayload =
  components['schemas']['UpdateAcademicYearInput']

export interface AcademicYearColumnActions {
  showActions: boolean
  canUpdate: boolean
  canDelete: boolean
  onEdit: (academicYear: AcademicYear) => void
  onDelete: (
    academicYear: AcademicYear,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
  onActivate: (academicYear: AcademicYear) => void
  onDeactivate: (academicYear: AcademicYear) => void
}
