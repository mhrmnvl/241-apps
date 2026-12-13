import { extractHHMM, formatIndonesianDate } from '@/shared/time'

const EVENT_TYPE_LABELS: Record<string, string> = {
  SEMESTER_START: 'Awal Semester',
  SEMESTER_END: 'Akhir Semester',
  EXAM_MID: 'ASTS',
  EXAM_FINAL: 'ASAS',
  REGISTRATION: 'Registrasi',
  HOLIDAY_NATIONAL: 'Libur Nasional',
  HOLIDAY_WEEKLY: 'Libur Mingguan',
  HOLIDAY_SCHOOL: 'Libur Sekolah',
  STUDY: 'KBM',
}

export function useCalendarFormat() {
  function formatClock(value?: string | null): string | null {
    const hhmm = extractHHMM(value)
    return hhmm || null
  }

  function formatHourRange(
    startTime?: string | null,
    endTime?: string | null,
  ): string | null {
    const start = formatClock(startTime)
    const end = formatClock(endTime)
    if (!start || !end) return null
    return `${start} – ${end}`
  }

  function formatShortDate(dateStr?: string | null): string {
    return formatIndonesianDate(dateStr, 'short')
  }

  function formatLongDate(dateStr?: string | null): string {
    return formatIndonesianDate(dateStr, 'long')
  }

  function formatDateRange(
    startDate?: string | null,
    endDate?: string | null,
  ): string {
    const start = startDate ? formatLongDate(startDate) : ''
    const end = endDate ? formatLongDate(endDate) : ''
    if ((!start || start === '-') && (!end || end === '-')) return '-'
    if (!end || end === '-' || start === end) return start
    if (!start || start === '-') return end
    return `${start} – ${end}`
  }

  function formatEventType(type?: string | null): string {
    if (!type) return 'Kegiatan'
    return EVENT_TYPE_LABELS[type] ?? 'Kegiatan'
  }

  return {
    formatClock,
    formatHourRange,
    formatShortDate,
    formatDateStr: formatShortDate,
    formatLongDate,
    formatDateRange,
    formatEventType,
  }
}
