import { describe, expect, it } from 'vitest'
import type { StudentRef } from '@/features/lookup/student'
import type { ExamScore } from '../types'
import { withAbsentStudents } from './withAbsentStudents'

function makeScore(overrides: Partial<ExamScore> = {}): ExamScore {
  return {
    id: 'es-1',
    examSessionId: 'sess-1',
    enrollmentId: 'enr-1',
    studentId: 'stu-1',
    studentName: 'Ahmad',
    studentNis: '241001',
    studentGender: 'MALE',
    subjectId: 'sub-1',
    gradeId: 'grd-1',
    classroomId: 'cls-1',
    classroomName: '7A',
    semesterId: 'sem-1',
    examTitle: 'ASAS',
    eventId: 'ev-1',
    eventName: 'ASAS Ganjil',
    examType: 'FINAL',
    rawScore: 80,
    maxScore: 100,
    score: 80,
    gradedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

function makeStudent(id: string, name: string, nis: string): StudentRef {
  return {
    id,
    userId: `user-${id}`,
    nis,
    nisn: `00${nis}`,
    status: 'ACTIVE',
    enrollments: [],
    user: {
      id: `user-${id}`,
      identifier: nis,
      isActive: true,
      profile: {
        name,
        gender: 'FEMALE',
      },
    },
  }
}

describe('withAbsentStudents', () => {
  it('appends roster students missing from scored rows as absent entries', () => {
    const scored = [makeScore({ studentId: 'stu-1' })]
    const roster = [
      makeStudent('stu-1', 'Ahmad', '241001'),
      makeStudent('stu-2', 'Fatimah', '241002'),
    ]

    const merged = withAbsentStudents(scored, roster)

    expect(merged).toHaveLength(2)
    expect(merged[1]).toMatchObject({
      id: 'absent-stu-2',
      studentId: 'stu-2',
      studentName: 'Fatimah',
      studentNis: '241002',
      studentGender: 'FEMALE',
      rawScore: 0,
      score: 0,
      absent: true,
    })
  })

  it('returns empty array when scored list is empty', () => {
    expect(
      withAbsentStudents([], [makeStudent('stu-1', 'Ahmad', '241001')]),
    ).toEqual([])
  })
})
