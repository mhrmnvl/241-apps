import { describe, expect, it } from 'vitest'
import { gradeText } from './grade'

describe('gradeText', () => {
  it('shows a numbered grade in roman numerals', () => {
    expect(gradeText('Kelas 7')).toBe('VII')
    expect(gradeText('kelas 12')).toBe('XII')
    expect(gradeText('9')).toBe('IX')
  })

  it('drops the label from a grade already written in roman numerals', () => {
    expect(gradeText('Tingkat VIII')).toBe('VIII')
    expect(gradeText('VII')).toBe('VII')
  })

  it('keeps other names and shows a dash for a missing one', () => {
    expect(gradeText('Tahfidz')).toBe('Tahfidz')
    expect(gradeText('13')).toBe('13')
    expect(gradeText(null)).toBe('-')
    expect(gradeText(undefined)).toBe('-')
  })
})
