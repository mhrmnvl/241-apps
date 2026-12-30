import { describe, expect, it } from 'vitest'
import { ELEMENTS } from '../data/elements'
import { arabicDigits } from './arabicDigits'
import { electronShells } from './electronShells'
import { shapeFacts } from './shapeFacts'
import { convertUnit } from './unitConversion'

describe('shapeFacts', () => {
  it('gives area and edge of each shape', () => {
    expect(shapeFacts('rectangle', 8, 5)).toEqual({ area: 40, edge: 26 })
    expect(shapeFacts('triangle', 8, 3)).toEqual({ area: 12, edge: 18 })
    const circle = shapeFacts('circle', 14, 1)
    expect(circle.area).toBeCloseTo(153.94, 2)
    expect(circle.edge).toBeCloseTo(43.98, 2)
  })
})

describe('electronShells', () => {
  it('fills the shells from the inside out', () => {
    expect(electronShells(1)).toEqual([1])
    expect(electronShells(6)).toEqual([2, 4])
    expect(electronShells(18)).toEqual([2, 8, 8])
    expect(electronShells(20)).toEqual([2, 8, 8, 2])
  })

  it('has twenty elements in order', () => {
    expect(ELEMENTS).toHaveLength(20)
    expect(new Set(ELEMENTS.map(({ symbol }) => symbol)).size).toBe(20)
  })
})

describe('convertUnit', () => {
  it('converts within one kind of measure', () => {
    expect(convertUnit(1.5, 'km', 'm')).toBe(1500)
    expect(convertUnit(250, 'g', 'kg')).toBe(0.25)
    expect(convertUnit(0.1, 'm', 'cm')).toBe(10)
    expect(convertUnit(90, 'menit', 'jam')).toBe(1.5)
  })

  it('converts temperature with its own zero', () => {
    expect(convertUnit(100, '°C', '°F')).toBe(212)
    expect(convertUnit(-40, '°F', '°C')).toBe(-40)
    expect(convertUnit(0, '°C', 'K')).toBe(273.15)
  })

  it('refuses two kinds that do not match', () => {
    expect(convertUnit(1, 'km', 'kg')).toBeNull()
    expect(convertUnit(1, 'km', 'mil')).toBeNull()
  })
})

describe('arabicDigits', () => {
  it('writes each digit in Arabic and leaves other signs', () => {
    expect(arabicDigits('241')).toBe('٢٤١')
    expect(arabicDigits('0567 / 89')).toBe('٠٥٦٧ / ٨٩')
  })
})
