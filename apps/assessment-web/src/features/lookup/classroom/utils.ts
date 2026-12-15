import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import type { FilterOption } from '@mts241alikhlash/web-shared/types/filter.types'

export interface GradeRef {
  gradeId?: string | null
  grade?: { level?: number; name: string } | null
  classroomLevelId?: string | null
  classroomLevel?: { level?: number; name: string } | null
}

export function gradeIdOf(classroom: GradeRef | undefined): string {
  return classroom?.gradeId ?? classroom?.classroomLevelId ?? ''
}

export function gradeLabelOf(classroom: GradeRef | undefined): string {
  return gradeText(classroom?.grade?.name ?? classroom?.classroomLevel?.name)
}

export function gradeLevelOf(classroom: GradeRef | undefined): number {
  return classroom?.grade?.level ?? classroom?.classroomLevel?.level ?? 0
}

export function sortClassrooms<
  T extends {
    code?: string | null
    displayName?: string | null
    name?: string | null
  },
>(classrooms: T[]): T[] {
  return [...classrooms].sort((a, b) => {
    const labelA = a.displayName ?? a.code ?? a.name ?? ''
    const labelB = b.displayName ?? b.code ?? b.name ?? ''
    return labelA.localeCompare(labelB, 'id', { numeric: true })
  })
}

export function buildGradeFilterOptions(
  classrooms: (GradeRef & { id: string })[],
  allowedClassroomIds: Set<string>,
): FilterOption[] {
  const grades = new Map<
    string,
    { value: string; label: string; level: number }
  >()
  for (const classroom of classrooms) {
    if (!allowedClassroomIds.has(classroom.id)) continue
    const id = gradeIdOf(classroom)
    if (!id || grades.has(id)) continue
    grades.set(id, {
      value: id,
      label: gradeLabelOf(classroom),
      level: gradeLevelOf(classroom),
    })
  }
  return [...grades.values()]
    .sort(
      (a, b) =>
        a.level - b.level ||
        a.label.localeCompare(b.label, 'id', { numeric: true }),
    )
    .map(({ value, label }) => ({ value, label }))
}

export function filterClassroomsByGrade<T extends GradeRef & { id: string }>(
  classrooms: T[],
  gradeId: string,
  everyGrade: string,
): T[] {
  if (gradeId === everyGrade) return classrooms
  return classrooms.filter((classroom) => gradeIdOf(classroom) === gradeId)
}
