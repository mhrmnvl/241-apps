import { describe, expect, it } from 'vitest'
import { trophyKind } from './trophyKind'

describe('trophyKind', () => {
  it.each([
    ['Juara 1', 'cup'],
    ['Juara I', 'cup'],
    ['Juara Umum', 'cup'],
    ['Juara 2', 'medal'],
    ['juara iii', 'medal'],
    ['Juara 10', 'certificate'],
    ['Juara Harapan 1', 'certificate'],
    ['Finalis', 'certificate'],
    [null, 'certificate'],
  ])('draws %s as a %s', (rank, kind) => {
    expect(trophyKind(rank)).toBe(kind)
  })
})
