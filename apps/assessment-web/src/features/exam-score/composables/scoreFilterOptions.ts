import type { Classroom } from '@/features/lookup/classroom'
import {
  gradeIdOf,
  gradeLabelOf,
  gradeLevelOf,
} from '@/features/lookup/classroom'
import type {
  ExamAdjustmentScope,
  ExamAdjustmentType,
  ExamScoreDto,
  ExamScoreOption,
} from '../types'

const NO_PERIOD = 'tanpa-periode'
const PERIOD_ORDER: Record<string, number> = { MIDTERM: 0, FINAL: 1 }

export function periodKeyOf(row: ExamScoreDto): string {
  return row.eventId ?? NO_PERIOD
}

export function toAdjustmentType(
  value: string | null | undefined,
): ExamAdjustmentType | undefined {
  return value === 'MIDTERM' || value === 'FINAL' ? value : undefined
}

function byLabel(a: ExamScoreOption, b: ExamScoreOption): number {
  return a.label.localeCompare(b.label, 'id', { numeric: true })
}

export function buildGradeLabelMap(
  classrooms: Classroom[],
): Map<string, string> {
  const map = new Map<string, string>()
  for (const classroom of classrooms) {
    const id = gradeIdOf(classroom)
    if (id && !map.has(id)) map.set(id, gradeLabelOf(classroom))
  }
  return map
}

export function buildPeriodOptions(scores: ExamScoreDto[]): ExamScoreOption[] {
  const seen = new Map<string, { label: string; order: number }>()
  for (const row of scores) {
    const key = periodKeyOf(row)
    if (!seen.has(key)) {
      seen.set(key, {
        label: row.eventName ?? 'Tanpa periode',
        order: PERIOD_ORDER[row.examType ?? ''] ?? 2,
      })
    }
  }
  return [...seen.entries()]
    .sort(
      ([, a], [, b]) =>
        a.order - b.order ||
        a.label.localeCompare(b.label, 'id', { numeric: true }),
    )
    .map(([value, item]) => ({ value, label: item.label }))
}

export function buildGradeOptions(
  inPeriod: ExamScoreDto[],
  gradeLabelById: Map<string, string>,
  classroomById: Map<string, Classroom>,
): ExamScoreOption[] {
  const seen = new Map<string, { label: string; level: number }>()
  for (const row of inPeriod) {
    if (!seen.has(row.gradeId)) {
      const fromLookup =
        gradeLabelById.get(row.gradeId) ??
        gradeLabelOf(classroomById.get(row.classroomId))
      seen.set(row.gradeId, {
        label:
          fromLookup !== '-'
            ? fromLookup
            : `Tingkat ${row.gradeId.slice(0, 8)}`,
        level: gradeLevelOf(classroomById.get(row.classroomId)) ?? 0,
      })
    }
  }
  return [...seen.entries()]
    .sort(([, a], [, b]) => a.level - b.level || a.label.localeCompare(b.label))
    .map(([value, item]) => ({ value, label: item.label }))
}

export function buildClassroomOptions(
  inGrade: ExamScoreDto[],
  classroomById: Map<string, Classroom>,
): ExamScoreOption[] {
  const seen = new Map<string, string>()
  for (const row of inGrade) {
    seen.set(
      row.classroomId,
      row.classroomName ??
        classroomById.get(row.classroomId)?.code ??
        `Kelas ${row.classroomId.slice(0, 8)}`,
    )
  }
  return [...seen.entries()]
    .map(([value, label]) => ({ value, label }))
    .sort(byLabel)
}

export function buildSubjectOptions(
  inClassroom: ExamScoreDto[],
  subjectById: Map<string, string>,
): ExamScoreOption[] {
  const seen = new Map<string, string>()
  for (const row of inClassroom) {
    seen.set(
      row.subjectId,
      subjectById.get(row.subjectId) ?? `Mapel ${row.subjectId.slice(0, 8)}`,
    )
  }
  return [...seen.entries()]
    .map(([value, label]) => ({ value, label }))
    .sort(byLabel)
}

export function buildAdjustmentScope(
  inClassroom: ExamScoreDto[],
  subjectId: string,
): ExamAdjustmentScope | null {
  const first = inClassroom.find((row) => row.subjectId === subjectId)
  if (!first) return null
  return {
    classroomId: first.classroomId,
    subjectId: first.subjectId,
    semesterId: first.semesterId,
    examTitle: first.examTitle,
    eventName: first.eventName ?? undefined,
    examType: toAdjustmentType(first.examType),
  }
}
