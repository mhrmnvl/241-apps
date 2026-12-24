import { describe, expect, it } from 'vitest'
import { semesterLabel } from '../constants/labels'
import { findActive, semesterOfYear } from './academic-period'

const semester = (id: string, academicYearId: string, isActive = false) => ({
  id,
  academicYearId,
  isActive,
})

describe('findActive', () => {
  it('gives the active one and never another one', () => {
    const list = [semester('old', '25'), semester('now', '26', true)]
    expect(findActive(list)?.id).toBe('now')
    expect(findActive([semester('old', '25')])).toBeNull()
    expect(findActive([])).toBeNull()
    expect(findActive(undefined)).toBeNull()
  })
})

describe('semesterOfYear', () => {
  it('prefers the active semester of the year, otherwise its first', () => {
    const list = [
      semester('25-odd', '25'),
      semester('25-even', '25'),
      semester('26-odd', '26'),
      semester('26-even', '26', true),
    ]
    expect(semesterOfYear(list, '26')?.id).toBe('26-even')
    expect(semesterOfYear(list, '25')?.id).toBe('25-odd')
    expect(semesterOfYear(list, '24')).toBeNull()
  })
})

describe('semesterLabel', () => {
  it.each([
    ['ODD', 'Ganjil'],
    ['odd', 'Ganjil'],
    ['Ganjil', 'Ganjil'],
    [' EVEN ', 'Genap'],
    ['Pendek', 'Pendek'],
    ['', '-'],
    [null, '-'],
    [undefined, '-'],
  ])('names %s as %s', (stored, label) => {
    expect(semesterLabel(stored)).toBe(label)
  })
})
