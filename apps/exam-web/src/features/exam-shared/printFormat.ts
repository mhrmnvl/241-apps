import { gradeLevel } from '@mts241alikhlash/web-shared/utils/grade'
import { formatTime } from '@mts241alikhlash/web-shared/utils/format'

export const formatPrintRange = (startsAt: string, endsAt: string) =>
  `${formatTime(startsAt)} - ${formatTime(endsAt)}`

export const gradeOf = (classroomName: string | null): string | null => {
  const grade = gradeLevel(classroomName)
  return grade === null ? null : String(grade)
}
