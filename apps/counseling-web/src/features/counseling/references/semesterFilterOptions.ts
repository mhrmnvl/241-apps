import type { SemesterRef } from './types'

export function semesterFilterOptions(
  semesters: readonly SemesterRef[],
  allLabel = 'Semua semester',
): { value: string; label: string }[] {
  return [
    { value: 'ALL', label: allLabel },
    ...semesters.map((semester) => ({
      value: semester.id,
      label: semester.isActive ? `${semester.name} (Aktif)` : semester.name,
    })),
  ]
}
