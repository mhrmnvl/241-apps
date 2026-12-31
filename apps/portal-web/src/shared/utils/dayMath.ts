const DAY_MS = 86_400_000

export function shiftDay(day: string, days: number): string {
  return new Date(Date.parse(`${day}T00:00:00Z`) + days * DAY_MS)
    .toISOString()
    .slice(0, 10)
}

export function daysUntil(day: string, today: string): number {
  return Math.round((Date.parse(day) - Date.parse(today)) / DAY_MS)
}

export function recentDays(today: string, count: number): string[] {
  return Array.from({ length: count }, (_, index) =>
    shiftDay(today, index - count + 1),
  )
}

export function streakLength(days: string[], today: string): number {
  let day = days.includes(today) ? today : shiftDay(today, -1)
  let length = 0
  while (days.includes(day)) {
    length += 1
    day = shiftDay(day, -1)
  }
  return length
}

export function laterDay(today: string, months: number): string {
  const [year = 0, month = 1, day = 1] = today.split('-').map(Number)
  const lastDay = new Date(Date.UTC(year, month + months, 0)).getUTCDate()
  return new Date(Date.UTC(year, month - 1 + months, Math.min(day, lastDay)))
    .toISOString()
    .slice(0, 10)
}
