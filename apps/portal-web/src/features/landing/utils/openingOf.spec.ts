import { describe, expect, it } from 'vitest'
import { openingOf } from './openingOf'

describe('openingOf', () => {
  it('leaves a text alone that is short enough', () => {
    expect(openingOf('')).toBe('')
    expect(openingOf('Bait satu\nBait dua')).toBe('Bait satu\nBait dua')
    expect(openingOf('a'.repeat(480))).toBe('a'.repeat(480))
  })

  it('stops a long text after a whole word', () => {
    const opening = openingOf('kata '.repeat(1200))
    expect(opening.length).toBeLessThanOrEqual(421)
    expect(opening.endsWith('kata…')).toBe(true)
  })

  it('stops a poem after ten lines and keeps its breaks', () => {
    const lines = Array.from({ length: 30 }, (_, index) => `Baris ${index + 1}`)
    expect(openingOf(lines.join('\n'))).toBe(
      `${lines.slice(0, 10).join('\n')}…`,
    )
  })

  it('cuts one word without an end', () => {
    expect(openingOf('a'.repeat(6000))).toBe(`${'a'.repeat(420)}…`)
  })
})
