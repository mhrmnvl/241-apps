import { describe, expect, it } from 'vitest'
import type { StudentEnrollment } from '@/features/lookup/classroom'
import type {
  Attendance,
  AttendanceRecapItem,
  AttendanceTrendPoint,
} from '../types'
import {
  computeClassPercentage,
  computeMonthDelta,
  mergeGateSuggestions,
  mergeTrend,
} from './gateSuggestionMerge'

function makeEnrollment(
  id: string,
  name: string,
  nis: string,
): StudentEnrollment {
  return {
    id,
    studentId: `stu-${id}`,
    classroomId: 'cls-1',
    semesterId: 'sem-1',
    status: 'ACTIVE',
    enrolledAt: '2026-07-01T00:00:00Z',
    student: {
      id: `stu-${id}`,
      nis,
      userId: `u-${id}`,
      user: {
        id: `u-${id}`,
        identifier: nis,
        isActive: true,
        profile: { name },
      },
    },
  }
}

function makeTrendPoint(
  month: number,
  present: number,
  total: number,
): AttendanceTrendPoint {
  return {
    year: 2026,
    month,
    monthLabel: `Bulan ${month}`,
    PRESENT: present,
    SICK: 0,
    EXCUSED: 0,
    ABSENT: total - present,
    LATE: 0,
    total,
    percentage: Math.round((present / total) * 1000) / 10,
  }
}

describe('gateSuggestionMerge', () => {
  const enrollments = [
    makeEnrollment('enr-1', 'Ahmad', '241001'),
    makeEnrollment('enr-2', 'Budi', '241002'),
    makeEnrollment('enr-3', 'Citra', '241003'),
  ]

  it('merges scanned PRESENT, scanned LATE, unscanned decision flags, and lets saved records win', () => {
    const existing: Attendance[] = [
      {
        id: 'att-3',
        enrollmentId: 'enr-3',
        date: '2026-08-10',
        status: 'SICK',
        note: 'Demam',
      },
    ]

    const rows = mergeGateSuggestions(enrollments, existing, {
      available: true,
      date: '2026-08-10',
      suggestions: [
        {
          enrollmentId: 'enr-1',
          suggestedStatus: 'LATE',
          checkInAt: '2026-08-10T07:25:00.000Z',
          lateMinutes: 15,
        },
        {
          enrollmentId: 'enr-3',
          suggestedStatus: 'PRESENT',
          checkInAt: null,
          lateMinutes: 0,
        },
      ],
      unscannedEnrollmentIds: ['enr-2', 'enr-3'],
    })

    expect(rows[0]).toMatchObject({
      enrollmentId: 'enr-1',
      status: 'LATE',
      fromGate: true,
      gateCheckInAt: '2026-08-10T07:25:00.000Z',
      needsDecision: false,
    })
    expect(rows[1]).toMatchObject({
      enrollmentId: 'enr-2',
      status: 'PRESENT',
      fromGate: false,
      needsDecision: true,
    })
    expect(rows[2]).toMatchObject({
      enrollmentId: 'enr-3',
      status: 'SICK',
      note: 'Demam',
      existingId: 'att-3',
      fromGate: false,
      needsDecision: false,
    })
  })

  it('defaults to PRESENT without gate flags when gate is unreachable', () => {
    const rows = mergeGateSuggestions(enrollments, [], null)
    expect(rows).toHaveLength(3)
    expect(
      rows.every(
        (r) => r.status === 'PRESENT' && !r.fromGate && !r.needsDecision,
      ),
    ).toBe(true)
  })

  it('merges multi-classroom monthly trends and recomputes percentages', () => {
    const merged = mergeTrend([
      [makeTrendPoint(9, 9, 10), makeTrendPoint(8, 5, 10)],
      [makeTrendPoint(9, 1, 10)],
    ])
    expect(merged.map((p) => [p.month, p.total, p.percentage])).toEqual([
      [8, 10, 50],
      [9, 20, 50],
    ])
  })

  it('computes class percentage and month delta', () => {
    const recap: AttendanceRecapItem[] = [
      {
        enrollmentId: 'enr-1',
        studentName: 'Ahmad',
        PRESENT: 8,
        LATE: 1,
        SICK: 1,
        EXCUSED: 0,
        ABSENT: 0,
        total: 10,
        percentage: 90,
      },
    ]
    expect(computeClassPercentage(recap)).toBe(90)
    expect(
      computeMonthDelta(
        [makeTrendPoint(8, 8, 10), makeTrendPoint(9, 9, 10)],
        9,
        2026,
      ),
    ).toBe(10)
    expect(computeMonthDelta([makeTrendPoint(9, 9, 10)], 9, 2026)).toBeNull()
  })
})
