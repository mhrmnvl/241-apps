import { describe, expect, it } from 'vitest'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { compareAssignmentsByClass } from './groupTeachingAssignments'

describe('compareAssignmentsByClass', () => {
  it('orders classes by grade level also without the level of the grade', () => {
    const codes = ['VIII-A', 'IX-B', 'VII-10', 'VII-2', 'IX-A']
    const sorted = codes
      .map((code) => ({ classroom: { code } }) as TeachingAssignment)
      .sort(compareAssignmentsByClass)
    expect(sorted.map((item) => item.classroom?.code)).toEqual([
      'VII-2',
      'VII-10',
      'VIII-A',
      'IX-A',
      'IX-B',
    ])
  })
})
