import {
  formatDate,
  formatTime,
  toTimeInput,
} from '@mts241alikhlash/web-shared/utils/format'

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
    return toTimeInput(value) ? formatTime(value) : null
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
    return formatDate(dateStr)
  }

  function formatLongDate(dateStr?: string | null): string {
    return formatDate(dateStr, 'long')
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
    formatEventType,
  }
}
