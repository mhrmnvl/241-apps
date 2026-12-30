export function monthDays(year: number, month: number): (string | null)[] {
  const prefix = `${year}-${String(month).padStart(2, '0')}`
  const blanks = (new Date(Date.UTC(year, month - 1, 1)).getUTCDay() + 6) % 7
  const length = new Date(Date.UTC(year, month, 0)).getUTCDate()
  return [
    ...Array.from({ length: blanks }, () => null),
    ...Array.from(
      { length },
      (_, index) => `${prefix}-${String(index + 1).padStart(2, '0')}`,
    ),
  ]
}

export function addMonths(
  year: number,
  month: number,
  step: number,
): { year: number; month: number } {
  const count = year * 12 + month - 1 + step
  return { year: Math.floor(count / 12), month: (count % 12) + 1 }
}
