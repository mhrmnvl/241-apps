import type { ScheduleDay, ScheduleLessonMap, ScheduleTimeSlot } from '../types'

export const FREE_PERIOD = '–'

export function appliesOn(slot: ScheduleTimeSlot, day: string): boolean {
  const days = slot.days ?? []
  return days.length === 0 || days.includes(day)
}

export function minutesOfTime(value: string): number {
  if (!value) return 0
  const parsed = new Date(value)
  if (!Number.isNaN(parsed.getTime())) {
    return parsed.getUTCHours() * 60 + parsed.getUTCMinutes()
  }
  const [hours, mins] = value.slice(0, 5).split(':')
  return (Number(hours) || 0) * 60 + (Number(mins) || 0)
}

export function slotsOverlap(
  a: ScheduleTimeSlot,
  b: ScheduleTimeSlot,
): boolean {
  return (
    minutesOfTime(a.startTime) < minutesOfTime(b.endTime) &&
    minutesOfTime(b.startTime) < minutesOfTime(a.endTime)
  )
}

export function buildSlotOverlay(
  timeSlots: ScheduleTimeSlot[],
  days: ScheduleDay[],
): {
  overlay: Record<string, Record<string, ScheduleTimeSlot>>
  absorbed: Set<string>
} {
  const lessonSlots = timeSlots.filter((slot) => slot.isLesson !== false)
  const interruptions = timeSlots.filter((slot) => slot.isLesson === false)
  const overlay: Record<string, Record<string, ScheduleTimeSlot>> = {}
  const absorbed = new Set<string>()

  for (const interruption of interruptions) {
    for (const lesson of lessonSlots) {
      if (!slotsOverlap(interruption, lesson)) continue
      absorbed.add(interruption.id)
      for (const day of days) {
        if (!appliesOn(interruption, day.value)) continue
        const lessonOverlay = overlay[lesson.id] ?? (overlay[lesson.id] = {})
        lessonOverlay[day.value] = interruption
      }
    }
  }
  return { overlay, absorbed }
}

export interface SheetCell {
  title: string
  subtitle?: string
  isInterruption?: boolean
}

export interface SheetRow {
  period: string
  time: string
  isInterruption: boolean
  spansAllDays: boolean
  cells: SheetCell[]
}

export interface ScheduleSheet {
  title: string
  subtitle: string
  dayLabels: string[]
  rows: SheetRow[]
}

export interface BuildSheetInput {
  title: string
  subtitle: string
  days: ScheduleDay[]
  timeSlots: ScheduleTimeSlot[]
  lessonMap: ScheduleLessonMap
  isPersonal: boolean
}

function clockDot(value: string): string {
  if (!value) return ''
  const parsed = new Date(value)
  if (!Number.isNaN(parsed.getTime())) {
    const h = String(parsed.getUTCHours()).padStart(2, '0')
    const m = String(parsed.getUTCMinutes()).padStart(2, '0')
    return `${h}.${m}`
  }
  return value.slice(0, 5).replace(':', '.')
}

export function buildScheduleSheet({
  title,
  subtitle,
  days,
  timeSlots,
  lessonMap,
  isPersonal,
}: BuildSheetInput): ScheduleSheet {
  const { overlay, absorbed } = buildSlotOverlay(timeSlots, days)

  const rows: SheetRow[] = timeSlots
    .filter((slot) => !absorbed.has(slot.id))
    .map((slot) => {
      const time = `${clockDot(slot.startTime)} - ${clockDot(slot.endTime)}`
      if (slot.isLesson === false) {
        const everyDay = (slot.days ?? []).length === 0
        return {
          period: slot.name,
          time,
          isInterruption: true,
          spansAllDays: everyDay,
          cells: everyDay
            ? [{ title: slot.name }]
            : days.map((day) => ({
                title: appliesOn(slot, day.value) ? slot.name : '',
              })),
        }
      }

      return {
        period: slot.name,
        time,
        isInterruption: false,
        spansAllDays: false,
        cells: days.map((day) => {
          const taken = overlay[slot.id]?.[day.value]
          if (taken) return { title: taken.name, isInterruption: true }

          const lesson = lessonMap[slot.id]?.[day.value]
          if (!lesson) return { title: FREE_PERIOD }

          return {
            title: lesson.subject?.name ?? '',
            subtitle: isPersonal
              ? (lesson.classroom?.code ?? lesson.classroom?.name ?? undefined)
              : (lesson.employee?.user?.profile?.name ?? undefined),
          }
        }),
      }
    })

  return {
    title,
    subtitle,
    dayLabels: days.map((day) => day.label),
    rows,
  }
}
