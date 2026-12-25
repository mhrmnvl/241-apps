export interface PeriodSemester {
  id: string
  academicYearId: string
  startDate?: string | null
  isActive?: boolean
  academicYear?: { name?: string } | null
  type?: { name?: string } | null
}
