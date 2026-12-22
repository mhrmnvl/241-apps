import { gradeLevel, gradeText } from '@mts241alikhlash/web-shared/utils/grade'

export const gradeOfClassroom = (name: string | null): string => {
  const grade = gradeLevel(name)
  return grade === null ? '-' : `Tingkat ${gradeText(String(grade))}`
}

export const classOfClassroom = (name: string | null): string =>
  name === null || name.trim() === '' ? '-' : name
