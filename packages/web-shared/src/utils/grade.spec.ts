import { describe, expect, it } from 'vitest'
import { compareGrades, gradeLevel, romanNumeral, gradeText } from './grade'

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

describe('gradeLevel', () => {
  it('reads roman and plain numbers inside a class name', () => {
    expect(gradeLevel('Kelas 7-A')).toBe(7)
    expect(gradeLevel('8B')).toBe(8)
    expect(gradeLevel('VIII-1')).toBe(8)
    expect(gradeLevel('kelas ix b')).toBe(9)
  })

  it('has no level for a name without a number', () => {
    expect(gradeLevel('Ruang Lab')).toBeNull()
    expect(gradeLevel('')).toBeNull()
    expect(gradeLevel(null)).toBeNull()
  })
})

describe('compareGrades', () => {
  it('orders classes by level, then by name', () => {
    expect(
      ['IX-A', 'VIII-A', 'VII-B', 'VII-A', 'VII-10', 'VII-2'].sort(
        compareGrades,
      ),
    ).toEqual(['VII-2', 'VII-10', 'VII-A', 'VII-B', 'VIII-A', 'IX-A'])
  })

  it('puts names without a level last', () => {
    expect(['Tahfidz', '10', null, 'VII'].sort(compareGrades)).toEqual([
      'VII',
      '10',
      null,
      'Tahfidz',
    ])
  })
})

describe('romanNumeral', () => {
  it('writes 1 to 12 and nothing else', () => {
    expect([1, 7, 12].map(romanNumeral)).toEqual(['I', 'VII', 'XII'])
    expect([0, 13, 1.5, Number.NaN].map(romanNumeral)).toEqual(['', '', '', ''])
  })
})
