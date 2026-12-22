import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import type { components } from '@mts241alikhlash/academic-api'
import type { ReferenceListItem } from '@/features/academic/reference-list'

export type Achievement = components['schemas']['AchievementDto']
export type SaveAchievementPayload =
  components['schemas']['SaveAchievementInput']
export type CompetitionRef = ReferenceListItem

export interface AchievementColumnActions {
  studentName: (row: Achievement) => string
  classroomCode: (row: Achievement) => string
  canUpdate: boolean
  canDelete: boolean
  onEdit: (item: Achievement) => void
  onDelete: (
    item: Achievement,
    callbacks: DeleteActionCallbacks,
  ) => Promise<void>
}
