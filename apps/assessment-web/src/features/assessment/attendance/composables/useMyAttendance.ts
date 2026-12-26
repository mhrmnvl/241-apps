import { ATTENDANCE_STATUS_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { attendanceApi } from '../api/attendanceApi'
import { ATTENDANCE_TEXT_CLASS } from '../constants/attendanceStatus'
import { buildCalendarDays, toDateKey } from '../logic/myAttendanceCalendar'
import { attendanceQueryKeys } from '../queryKeys'
import type { Attendance } from '../types'

export function useMyAttendance() {
  const now = new Date()
  const selectedMonth = ref(now.getMonth())
  const selectedYear = ref(now.getFullYear())

  const query = useQuery({
    queryKey: attendanceQueryKeys.my,
    queryFn: () => attendanceApi.listMyAttendances(),
  })

  const rows = computed(() => query.data.value ?? [])

  const attendanceMap = computed(() => {
    const map = new Map<string, Attendance[]>()
    for (const item of rows.value) {
      if (!item.date) continue
      const key = toDateKey(item.date)
      const list = map.get(key) ?? []
      list.push(item)
      map.set(key, list)
    }
    return map
  })

  const filteredRows = computed(() =>
    rows.value.filter((row) => {
      if (!row.date) return false
      const [yStr, mStr] = toDateKey(row.date).split('-')
      return (
        Number(yStr) === selectedYear.value &&
        Number(mStr) - 1 === selectedMonth.value
      )
    }),
  )

  const statItems = computed(() => {
    const count = (status: string) =>
      filteredRows.value.filter((row) => row.status === status).length
    return [
      {
        label: ATTENDANCE_STATUS_LABELS.PRESENT,
        value: count('PRESENT'),
        color: ATTENDANCE_TEXT_CLASS.PRESENT,
      },
      {
        label: ATTENDANCE_STATUS_LABELS.LATE,
        value: count('LATE'),
        color: ATTENDANCE_TEXT_CLASS.LATE,
      },
      {
        label: ATTENDANCE_STATUS_LABELS.SICK,
        value: count('SICK'),
        color: ATTENDANCE_TEXT_CLASS.SICK,
      },
      {
        label: ATTENDANCE_STATUS_LABELS.EXCUSED,
        value: count('EXCUSED'),
        color: ATTENDANCE_TEXT_CLASS.EXCUSED,
      },
      {
        label: ATTENDANCE_STATUS_LABELS.ABSENT,
        value: count('ABSENT'),
        color: ATTENDANCE_TEXT_CLASS.ABSENT,
      },
    ]
  })

  const calendarDays = computed(() =>
    buildCalendarDays(
      selectedYear.value,
      selectedMonth.value,
      attendanceMap.value,
    ),
  )

  function prevMonth() {
    if (selectedMonth.value === 0) {
      selectedMonth.value = 11
      selectedYear.value -= 1
    } else {
      selectedMonth.value -= 1
    }
  }

  function nextMonth() {
    if (selectedMonth.value === 11) {
      selectedMonth.value = 0
      selectedYear.value += 1
    } else {
      selectedMonth.value += 1
    }
  }

  function setToday() {
    const today = new Date()
    selectedMonth.value = today.getMonth()
    selectedYear.value = today.getFullYear()
  }

  const loadError = computed(() =>
    query.isLoadingError.value
      ? readServiceError(query.error.value, 'Gagal memuat kehadiran Anda.')
      : null,
  )

  return {
    loadError,
    isFetching: query.isFetching,
    reload: () => void query.refetch(),
    selectedMonth,
    selectedYear,
    statItems,
    calendarDays,
    prevMonth,
    nextMonth,
    setToday,
  }
}
