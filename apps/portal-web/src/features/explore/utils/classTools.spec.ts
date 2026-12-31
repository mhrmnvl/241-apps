import { describe, expect, it } from 'vitest'
import { STORY, STORY_START } from '../data/branchingStory'
import { makeGroups, readNames } from './classGroups'
import { packCards, unpackCards } from './flashcards'
import { morseSignals, toMorse } from './morse'
import { throwDice } from './throwDice'

describe('class groups', () => {
  it('reads names from lines and commas and skips empty ones', () => {
    expect(readNames('Ayu, Bimo\n\n  Citra ,\nDani')).toEqual([
      'Ayu',
      'Bimo',
      'Citra',
      'Dani',
    ])
  })

  it('keeps every name once and the sizes at most one apart', () => {
    const names = Array.from({ length: 11 }, (_, index) => `N${index}`)
    const groups = makeGroups(names, 4, () => 0.3)
    expect(groups.map((group) => group.length)).toEqual([3, 3, 3, 2])
    expect(new Set(groups.flat()).size).toBe(11)
    expect(groups.flat()).not.toEqual(names)
  })

  it('makes no empty group when there are few names', () => {
    expect(makeGroups(['Ayu', 'Bimo'], 5)).toHaveLength(2)
    expect(makeGroups([], 5)).toEqual([])
  })
})

describe('morse', () => {
  it('writes letters, numbers and words and skips unknown signs', () => {
    expect(toMorse('SOS')).toBe('... --- ...')
    expect(toMorse('mts 241!')).toBe('-- - ... / ..--- ....- .----')
  })

  it('keeps the official lengths of signs and pauses', () => {
    const lengths = morseSignals('.- / .').map(({ isOn, units }) =>
      isOn ? units : -units,
    )
    expect(lengths).toEqual([1, -1, 3, -7, 1])
    expect(morseSignals('. .').map(({ units }) => units)).toEqual([1, 3, 1])
  })
})

describe('throwDice', () => {
  it('counts every throw on one of six sides', () => {
    expect(throwDice(4, () => 0)).toEqual([4, 0, 0, 0, 0, 0])
    expect(throwDice(4, () => 0.999)).toEqual([0, 0, 0, 0, 0, 4])
    expect(throwDice(600).reduce((sum, count) => sum + count, 0)).toBe(600)
  })
})

describe('flashcards', () => {
  it('survives saving with commas and bars and drops broken ones', () => {
    const cards = [{ front: 'a, b | c', back: '100%' }]
    expect(unpackCards(packCards(cards))).toEqual(cards)
    expect(unpackCards(['tanpa-belakang', '|kosong'])).toEqual([])
  })
})

describe('branching story', () => {
  it('reaches every page and never leads to a missing one', () => {
    const reached = new Set([STORY_START])
    for (const id of reached) {
      for (const { to } of STORY.find((page) => page.id === id)?.choices ??
        []) {
        reached.add(to)
      }
    }
    expect([...reached].sort()).toEqual(STORY.map(({ id }) => id).sort())
    expect(STORY.filter(({ choices }) => choices.length === 0)).toHaveLength(5)
  })
})
