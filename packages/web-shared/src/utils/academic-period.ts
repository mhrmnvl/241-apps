export function findActive<T extends { isActive?: boolean }>(
  list: readonly T[] | null | undefined,
): T | null {
  return list?.find(({ isActive }) => isActive) ?? null
}

export function semesterOfYear<
  T extends { academicYearId: string; isActive?: boolean },
>(semesters: readonly T[], yearId: string): T | null {
  const inYear = semesters.filter((item) => item.academicYearId === yearId)
  return findActive(inYear) ?? inYear[0] ?? null
}
