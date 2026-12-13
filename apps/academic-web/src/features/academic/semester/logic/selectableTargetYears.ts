import type { AcademicYearRef } from '../types'

export function selectableTargetYears(
  years: readonly AcademicYearRef[],
  sourceAcademicYearId: string | null | undefined,
): AcademicYearRef[] {
  if (!sourceAcademicYearId) return []

  const source = years.find((year) => year.id === sourceAcademicYearId)
  if (source?.startYear === undefined) return []
  const sourceStart = source.startYear

  return years
    .filter(
      (year): year is AcademicYearRef & { startYear: number } =>
        year.startYear !== undefined && year.startYear > sourceStart,
    )
    .sort((a, b) => a.startYear - b.startYear)
}
