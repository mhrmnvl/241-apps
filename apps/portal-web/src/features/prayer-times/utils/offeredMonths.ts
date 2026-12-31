import { addMonths } from '@/features/landing/utils/monthDays'

const OFFERED_MONTHS = 12

export function offeredMonths(today: string): string[] {
  const [year = 0, month = 1] = today.split('-').map(Number)
  return Array.from({ length: OFFERED_MONTHS }, (_, step) => {
    const shown = addMonths(year, month, step)
    return `${shown.year}-${String(shown.month).padStart(2, '0')}`
  })
}
