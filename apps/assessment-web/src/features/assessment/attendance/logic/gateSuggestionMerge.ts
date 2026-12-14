import type { StudentEnrollment } from '@/features/lookup/classroom'
import type {
  Attendance,
  AttendanceInputRow,
  AttendanceRecapItem,
  AttendanceStatus,
  AttendanceSuggestionResult,
  AttendanceTrendPoint,
} from '../types'

export function mergeGateSuggestions(
  enrollments: StudentEnrollment[],
  existingAttendances: Attendance[],
  gate: AttendanceSuggestionResult | null,
): AttendanceInputRow[] {
  const attendanceMap = new Map(
    existingAttendances.map((item) => [item.enrollmentId, item]),
  )
  const suggestionMap = new Map(
    (gate?.suggestions ?? []).map((item) => [item.enrollmentId, item]),
  )
  const unscanned = new Set(gate?.unscannedEnrollmentIds ?? [])

  return enrollments.map((enrollment): AttendanceInputRow => {
    const existing = attendanceMap.get(enrollment.id)
    const suggestion = suggestionMap.get(enrollment.id)
    const status: AttendanceStatus =
      existing?.status ??
      (suggestion?.suggestedStatus === 'LATE' ? 'LATE' : 'PRESENT')

    return {
      enrollmentId: enrollment.id,
      studentName: enrollment.student?.user?.profile?.name ?? '-',
      nis: enrollment.student?.nis ?? '-',
      status,
      note: existing?.note ?? '',
      existingId: existing?.id,
      fromGate: !existing && Boolean(suggestion),
      gateCheckInAt: suggestion?.checkInAt ?? null,
      needsDecision: !existing && unscanned.has(enrollment.id),
    }
  })
}

export function mergeTrend(
  series: AttendanceTrendPoint[][],
): AttendanceTrendPoint[] {
  if (series.length === 1) return series[0] ?? []
  const byMonth = new Map<string, AttendanceTrendPoint>()
  for (const point of series.flat()) {
    const key = `${point.year}-${point.month}`
    const sum = byMonth.get(key)
    if (!sum) {
      byMonth.set(key, { ...point })
      continue
    }
    sum.PRESENT += point.PRESENT
    sum.SICK += point.SICK
    sum.EXCUSED += point.EXCUSED
    sum.ABSENT += point.ABSENT
    sum.LATE += point.LATE
    sum.total += point.total
  }
  return [...byMonth.values()]
    .map((point) => ({
      ...point,
      percentage:
        point.total === 0
          ? 0
          : Math.round(((point.PRESENT + point.LATE) / point.total) * 1000) /
            10,
    }))
    .sort((a, b) => a.year - b.year || a.month - b.month)
}

export function computeClassPercentage(
  recapItems: AttendanceRecapItem[],
): number {
  if (recapItems.length === 0) return 0
  const totals = recapItems.reduce(
    (acc, item) => {
      acc.attended += item.PRESENT + item.LATE
      acc.total += item.total
      return acc
    },
    { attended: 0, total: 0 },
  )
  if (totals.total === 0) return 0
  return Math.round((totals.attended / totals.total) * 1000) / 10
}

export function computeMonthDelta(
  trendData: AttendanceTrendPoint[],
  selectedMonth: number,
  selectedYear: number,
): number | null {
  const current = trendData.find(
    (point) => point.month === selectedMonth && point.year === selectedYear,
  )
  if (!current) return null
  const prevMonth = selectedMonth === 1 ? 12 : selectedMonth - 1
  const prevYear = selectedMonth === 1 ? selectedYear - 1 : selectedYear
  const previous = trendData.find(
    (point) => point.month === prevMonth && point.year === prevYear,
  )
  if (!previous) return null
  return Math.round((current.percentage - previous.percentage) * 10) / 10
}
