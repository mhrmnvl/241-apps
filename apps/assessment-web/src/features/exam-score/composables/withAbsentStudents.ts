import type { StudentRef } from '@/features/lookup/student'
import type { ExamScore } from '../types'

export function withAbsentStudents(
  scored: ExamScore[],
  roster: StudentRef[],
): ExamScore[] {
  const template = scored[0]
  if (template === undefined) return scored
  const has = new Set(scored.map((row) => row.studentId))
  const absent = roster
    .filter((student) => !has.has(student.id))
    .map<ExamScore>((student) => ({
      ...template,
      id: `absent-${student.id}`,
      examSessionId: '',
      enrollmentId: '',
      studentId: student.id,
      studentName: student.name ?? null,
      studentNis: student.nis || null,
      studentGender: student.gender ?? null,
      rawScore: 0,
      score: 0,
      gradedAt: '',
      absent: true,
    }))
  return [...scored, ...absent]
}
