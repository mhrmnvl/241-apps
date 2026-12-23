import { describe, expect, it } from 'vitest'
import { blankToNull, blankToUndefined } from './format'

describe('inventory shared formatters', () => {
  it('normalizes blank strings with blankToNull and blankToUndefined', () => {
    expect(blankToNull('  ')).toBeNull()
    expect(blankToNull('')).toBeNull()
    expect(blankToNull(null)).toBeNull()
    expect(blankToNull(undefined)).toBeNull()
    expect(blankToNull('abc')).toBe('abc')
    expect(blankToNull('  abc  ')).toBe('abc')

    expect(blankToUndefined(' ')).toBeUndefined()
    expect(blankToUndefined('')).toBeUndefined()
    expect(blankToUndefined(null)).toBeUndefined()
    expect(blankToUndefined(undefined)).toBeUndefined()
    expect(blankToUndefined('abc')).toBe('abc')
    expect(blankToUndefined('  abc  ')).toBe('abc')
  })
})
