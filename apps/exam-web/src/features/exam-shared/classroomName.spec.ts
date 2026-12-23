import { describe, expect, it } from 'vitest'
import { classOfClassroom, gradeOfClassroom } from './classroomName'

describe('classroomName', () => {
  it('formats grade and classroom labels cleanly', () => {
    expect(gradeOfClassroom('VII-A')).toBe('Tingkat VII')
    expect(gradeOfClassroom('Kelas 8-B')).toBe('Tingkat VIII')
    expect(gradeOfClassroom('IX')).toBe('Tingkat IX')
    expect(gradeOfClassroom(null)).toBe('-')
    expect(classOfClassroom(' VII-A ')).toBe(' VII-A ')
    expect(classOfClassroom('   ')).toBe('-')
    expect(classOfClassroom(null)).toBe('-')
  })
})
