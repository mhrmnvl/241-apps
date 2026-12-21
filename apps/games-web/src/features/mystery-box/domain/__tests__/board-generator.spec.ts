import { describe, expect, it } from 'vitest'
import { createSeedPacks } from '@/features/question-bank/domain/seed-packs'
import { computeSurpriseCount, generateBoard } from '../board-generator'

describe('generateBoard', () => {
  it('adds surprise cards on top of all selected questions without dropping any question', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const cells = generateBoard(pack.questions, {
      questionLimit: 10,
      shuffleBoxes: true,
      enableSurprises: true,
      random: () => 0.5,
    })
    const questionCells = cells.filter((c) => c.kind === 'QUESTION')
    const surpriseCells = cells.filter((c) => c.kind === 'SURPRISE')
    expect(questionCells).toHaveLength(10)
    expect(surpriseCells).toHaveLength(computeSurpriseCount(10))
    expect(cells.map((c) => c.number)).toEqual(
      Array.from({ length: 12 }, (_, i) => i + 1),
    )
  })

  it('produces zero surprise cards when enableSurprises is false', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const cells = generateBoard(pack.questions, {
      questionLimit: 8,
      shuffleBoxes: false,
      enableSurprises: false,
    })
    expect(cells).toHaveLength(8)
    expect(cells.every((c) => c.kind === 'QUESTION')).toBe(true)
  })

  it('preserves exact question order when shuffleBoxes is false and enableSurprises is true', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const expectedIds = pack.questions.slice(0, 6).map((q) => q.id)
    const cells = generateBoard(pack.questions, {
      questionLimit: 6,
      shuffleBoxes: false,
      enableSurprises: true,
      random: () => 0.3,
    })
    const questionIds = cells
      .filter((c) => c.kind === 'QUESTION')
      .map((c) => c.question.id)
    expect(questionIds).toEqual(expectedIds)
    expect(cells.some((c) => c.kind === 'SURPRISE')).toBe(true)
  })
})
