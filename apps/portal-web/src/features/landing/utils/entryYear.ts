const LAST_PRIMARY_GRADE = 6
const FIRST_MONTH = 7

export function entryAcademicYear(grade: number, today: string): string {
  const [year = 0, month = 0] = today.split('-').map(Number)
  const current = month >= FIRST_MONTH ? year : year - 1
  const entry = current + LAST_PRIMARY_GRADE - grade + 1
  return `${entry}/${entry + 1}`
}
