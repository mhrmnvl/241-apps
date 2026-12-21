import type { Calendar } from '@event-calendar/vue'
import type { CalendarEventData } from '../types'

export const CALENDAR_MONTHS = [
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
]

const EVENT_COLORS = [
  'var(--primary)',
  'var(--success)',
  'var(--chart-1)',
  'var(--chart-2)',
  'var(--info)',
  'var(--chart-3)',
  'var(--warning)',
  'var(--destructive)',
] as const

const ISO_DATE_RE = /^(\d{4})-(\d{2})-(\d{2})/

export function buildCalendarYears(
  baseYear = new Date().getFullYear(),
): string[] {
  return Array.from({ length: 15 }, (_, index) => String(baseYear - 5 + index))
}

export function addOneIsoDay(dateStr: string): string {
  const match = ISO_DATE_RE.exec(dateStr.trim())
  if (!match) return dateStr
  const year = Number(match[1])
  const month = Number(match[2])
  const day = Number(match[3])
  const next = new Date(Date.UTC(year, month - 1, day + 1))
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${next.getUTCFullYear()}-${pad(next.getUTCMonth() + 1)}-${pad(next.getUTCDate())}`
}

export function resolveEventColor(id?: string): string {
  if (!id) return EVENT_COLORS[0]
  let hash = 0
  for (let i = 0; i < id.length; i += 1) {
    hash = id.charCodeAt(i) + ((hash << 5) - hash)
  }
  const index = Math.abs(hash) % EVENT_COLORS.length
  return EVENT_COLORS[index] ?? EVENT_COLORS[0]
}

export function mapEventsForEventCalendar(
  events: readonly CalendarEventData[],
): Calendar.EventInput[] {
  return events.map((event) => {
    const start = event.startDate.slice(0, 10)
    const end = addOneIsoDay(event.endDate.slice(0, 10))
    return {
      id: event.id,
      title: event.title,
      start,
      end,
      allDay: true,
      backgroundColor: resolveEventColor(event.id),
      textColor: 'var(--primary-foreground)',
      classNames: ['ec-cal-custom'],
    }
  })
}

export function holidayTheme(
  weeklyHolidays: readonly number[],
): (theme: Calendar.Theme) => Calendar.Theme {
  return (theme) => {
    const weekdays = theme.weekdays
    if (!Array.isArray(weekdays)) return theme
    return {
      ...theme,
      weekdays: weekdays.map((name, day) =>
        weeklyHolidays.includes(day) ? `${name} ec-holiday` : name,
      ),
    }
  }
}
