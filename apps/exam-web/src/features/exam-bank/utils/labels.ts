import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'

export function gradeLabel(grade: {
  level?: number | null
  name?: string | null
}): string {
  if (grade.name) return gradeText(grade.name)
  return grade.level === null || grade.level === undefined
    ? '-'
    : gradeText(String(grade.level))
}
