import { describe, expect, it } from 'vitest'
import { numberToIndonesianWords } from './numberToIndonesianWords'

describe('numberToIndonesianWords', () => {
  it('spells boundary and compound numbers in Indonesian', () => {
    expect(numberToIndonesianWords(0)).toBe('nol')
    expect(numberToIndonesianWords(10)).toBe('sepuluh')
    expect(numberToIndonesianWords(11)).toBe('sebelas')
    expect(numberToIndonesianWords(17)).toBe('tujuh belas')
    expect(numberToIndonesianWords(75)).toBe('tujuh puluh lima')
    expect(numberToIndonesianWords(90)).toBe('sembilan puluh')
    expect(numberToIndonesianWords(100)).toBe('seratus')
  })

  it('throws RangeError for numbers outside 0..100', () => {
    expect(() => numberToIndonesianWords(-1)).toThrow(RangeError)
    expect(() => numberToIndonesianWords(101)).toThrow(RangeError)
  })
})
