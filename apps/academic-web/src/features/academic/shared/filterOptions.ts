import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import type { AcademicYear } from '@/features/academic/academic-year'
import type { Semester } from '@/features/academic/semester'

export function academicYearFilterOptions(
  years: Pick<AcademicYear, 'id' | 'name' | 'isActive'>[],
  defaultScope: 'active' | 'all' = 'active',
) {
  const active = defaultScope === 'active' ? findActive(years) : undefined
  return [
    {
      value: '',
      label: active ? `${active.name} (Aktif)` : 'Semua Tahun Ajaran',
    },
    ...years
      .filter((year) => year.id !== active?.id)
      .map((year) => ({
        value: year.id,
        label: `${year.name}${year.isActive ? ' (Aktif)' : ''}`,
      })),
  ]
}

export function semesterFilterOptions(
  semesters: Pick<Semester, 'id' | 'academicYear' | 'type'>[],
) {
  return semesters.map((semester) => ({
    value: semester.id,
    label: `${semester.academicYear.name} ${semester.type.name}`,
  }))
}
