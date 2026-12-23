import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'

export type Day = components['schemas']['Day']
export type TimeSlot = components['schemas']['TimeSlotDto']
export type TimeSlotType = components['schemas']['TimeSlotTypeDto']
export type CreateTimeSlotPayload = components['schemas']['CreateTimeSlotInput']
export type UpdateTimeSlotPayload = components['schemas']['UpdateTimeSlotInput']
export type CreateTimeSlotTypePayload =
  components['schemas']['CreateTimeSlotTypeInput']
export type UpdateTimeSlotTypePayload =
  components['schemas']['UpdateTimeSlotTypeInput']

export interface TimeSlotTypeColumnActions {
  showActions?: boolean
  canUpdate?: boolean
  canDelete?: boolean
  onEdit?: (item: TimeSlotType) => void
  onDelete?: (
    item: TimeSlotType,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
