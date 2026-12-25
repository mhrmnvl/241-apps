import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import type { AcademicYearRefItem, SemesterRefItem } from '../../shared/types'
import { reportsService } from '../services/reportsService'
import { queryKeys } from '@/shared/queryKeys'

export interface SemesterPresetOption {
  id: string
  label: string
  startDate: string
  endDate: string
  isActive: boolean
}

export function buildSemesterPresets(
  years: AcademicYearRefItem[],
  semesters: SemesterRefItem[],
): SemesterPresetOption[] {
  const yearById = new Map(years.map((year) => [year.id, year.name]))
  return semesters
    .filter(
      (sem): sem is SemesterRefItem & { startDate: string; endDate: string } =>
        Boolean(sem.startDate && sem.endDate),
    )
    .map((sem) => {
      const yearLabel = sem.academicYearName ?? yearById.get(sem.academicYearId)
      const semLabel = sem.typeName ?? `Semester ${sem.sequence}`
      return {
        id: sem.id,
        label: yearLabel ? `${yearLabel} - ${semLabel}` : semLabel,
        startDate: sem.startDate.slice(0, 10),
        endDate: sem.endDate.slice(0, 10),
        isActive: sem.isActive,
      }
    })
}

export function useSemesterPresets() {
  const yearsQuery = useQuery({
    queryKey: queryKeys.referencesAcademicYears,
    queryFn: () => reportsService.listAcademicYears(),
  })

  const semestersQuery = useQuery({
    queryKey: queryKeys.referencesSemesters,
    queryFn: () => reportsService.listSemesters(),
  })

  const semesterPresets = computed(() =>
    buildSemesterPresets(
      yearsQuery.data.value ?? [],
      semestersQuery.data.value ?? [],
    ),
  )

  return { semesterPresets }
}
