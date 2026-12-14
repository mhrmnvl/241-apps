import { describe, expect, it } from 'vitest'
import type { ExamActivityRecord } from '@/features/exam-activity/types'
import { scheduleOfActivity } from './examPrintService'

const activity = (packageId: string | null): ExamActivityRecord => ({
  id: 'a1',
  autoStatus: true,
  category: 'EXAM',
  type: 'FINAL',
  semesterId: 'sem-1',
  eventId: 'e1',
  gradeId: 'g7',
  gradeName: 'VII',
  subjectId: 'sub-1',
  subjectName: 'Tafsir',
  packageId,
  deliveryMode: 'OFFLINE',
  offlineKind: 'WRITTEN',
  maxScore: 50,
  durationMinutes: 75,
  startsAt: '2026-11-24T00:00:00.000Z',
  endsAt: '2026-11-24T01:15:00.000Z',
  status: 'SCHEDULED',
  tokenMode: 'STATIC',
  tokenRotation: 0,
  policy: {
    allowWeb: true,
    autoCloseGraceMinutes: 15,
    autoOpenLeadMinutes: 5,
    focusThresholdMs: 3000,
    gapRecordedMs: 30000,
    gapTokenMs: 120000,
    gapViolationFrom: 3,
    heartbeatIntervalMs: 15000,
    lateToleranceMinutes: 15,
    minSubmitMinutes: 0,
    shuffleChoices: false,
    shuffleQuestions: false,
    tokenSlotSeconds: 300,
    violationLimit: 3,
  },
})

describe('scheduleOfActivity', () => {
  it('titles a package-less activity by its subject name', () => {
    const schedule = scheduleOfActivity(activity(null))

    expect(schedule.packageTitle).toBe('Tafsir')
    expect(schedule.packageId).toBe('a1')
    expect(schedule.deliveryMode).toBe('OFFLINE')
  })
})
