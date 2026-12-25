import type { AcademicYear } from '@/features/academic/academic-year'
import type { Semester } from '@/features/academic/semester'

export function academicYearFilterOptions(
  years: Pick<AcademicYear, 'id' | 'name' | 'isActive'>[],
) {
  return [
    { value: '', label: 'Semua Tahun Ajaran' },
    ...years.map((year) => ({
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
    label: `${semester.academicYear.name} ${semester.type.name === 'EVEN' ? 'Genap' : 'Ganjil'}`,
  }))
}
