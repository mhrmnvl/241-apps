import type { Attendance } from '../types'

export const INDONESIAN_MONTHS = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
] as const

export const INDONESIAN_DAY_NAMES = [
  'Senin',
  'Selasa',
  'Rabu',
  'Kamis',
  'Jumat',
  'Sabtu',
  'Minggu',
] as const

export interface CalendarDayCell {
  date: Date
  dateStr: string
  dayNumber: number
  isCurrentMonth: boolean
  isToday: boolean
  isSunday: boolean
  attendances: Attendance[]
}

export function toDateKey(dateInput: string | Date): string {
  if (typeof dateInput === 'string' && /^\d{4}-\d{2}-\d{2}/.test(dateInput)) {
    return dateInput.slice(0, 10)
  }
  const d = new Date(dateInput)
  const y = d.getFullYear()
  const m = String(d.getMonth() + 1).padStart(2, '0')
  const day = String(d.getDate()).padStart(2, '0')
  return `${y}-${m}-${day}`
}

export function buildCalendarDays(
  year: number,
  month: number,
  attendanceMap: Map<string, Attendance[]>,
  today: Date = new Date(),
): CalendarDayCell[] {
  const todayKey = toDateKey(today)
  const firstDay = new Date(year, month, 1)
  const lastDay = new Date(year, month + 1, 0)
  const daysInMonth = lastDay.getDate()
  const startDayIndex = (firstDay.getDay() + 6) % 7
  const days: CalendarDayCell[] = []

  const prevMonthLastDay = new Date(year, month, 0).getDate()
  for (let i = startDayIndex - 1; i >= 0; i -= 1) {
    const dayNum = prevMonthLastDay - i
    const d = new Date(year, month - 1, dayNum)
    const dateStr = toDateKey(d)
    days.push({
      date: d,
      dateStr,
      dayNumber: dayNum,
      isCurrentMonth: false,
      isToday: dateStr === todayKey,
      isSunday: d.getDay() === 0,
      attendances: attendanceMap.get(dateStr) ?? [],
    })
  }

  for (let dayNum = 1; dayNum <= daysInMonth; dayNum += 1) {
    const d = new Date(year, month, dayNum)
    const dateStr = toDateKey(d)
    days.push({
      date: d,
      dateStr,
      dayNumber: dayNum,
      isCurrentMonth: true,
      isToday: dateStr === todayKey,
      isSunday: d.getDay() === 0,
      attendances: attendanceMap.get(dateStr) ?? [],
    })
  }

  const totalSlots = Math.ceil(days.length / 7) * 7
  const remaining = totalSlots - days.length
  for (let dayNum = 1; dayNum <= remaining; dayNum += 1) {
    const d = new Date(year, month + 1, dayNum)
    const dateStr = toDateKey(d)
    days.push({
      date: d,
      dateStr,
      dayNumber: dayNum,
      isCurrentMonth: false,
      isToday: dateStr === todayKey,
      isSunday: d.getDay() === 0,
      attendances: attendanceMap.get(dateStr) ?? [],
    })
  }

  return days
}
