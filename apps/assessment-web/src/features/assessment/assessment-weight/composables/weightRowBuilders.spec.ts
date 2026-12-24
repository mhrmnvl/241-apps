import { describe, expect, it } from 'vitest'
import type { Classroom } from '@/features/lookup/classroom'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import {
  buildClassroomWeightRows,
  buildGradeWeightRows,
} from './weightRowBuilders'

const CODES = ['VIII-A', 'IX-B', 'VII-10', 'VII-2', 'IX-A']

const classrooms = new Map(
  CODES.map((code) => {
    const grade = code.split('-')[0]
    return [
      code,
      {
        id: code,
        code,
        gradeId: grade,
        grade: { id: grade, name: grade },
      } as Classroom,
    ]
  }),
)
const assignments = CODES.map(
  (code) =>
    ({ id: code, classroomId: code, subjectId: 'fikih' }) as TeachingAssignment,
)

describe('weight rows', () => {
  it('lists classes by grade level', () => {
    const rows = buildClassroomWeightRows(
      assignments,
      classrooms,
      new Map(),
      {},
      '',
    )
    expect(rows.map((row) => row.classroomCode)).toEqual([
      'VII-2',
      'VII-10',
      'VIII-A',
      'IX-A',
      'IX-B',
    ])
  })

  it('lists grades by level', () => {
    const rows = buildGradeWeightRows(assignments, classrooms, '')
    expect(rows.map((row) => row.id)).toEqual(['VII', 'VIII', 'IX'])
  })
})
