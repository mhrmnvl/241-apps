import { describe, expect, it } from 'vitest'
import { createSeedPacks } from '../seed-packs'
import { questionPackSchema } from '../types'

describe('createSeedPacks', () => {
  it('produces 2 valid packs of 12 mixed questions matching questionPackSchema', () => {
    const packs = createSeedPacks()
    expect(packs).toHaveLength(2)
    for (const pack of packs) {
      expect(questionPackSchema.safeParse(pack).success).toBe(true)
      expect(pack.questions).toHaveLength(12)
      expect(pack.questions.some((q) => q.type === 'MULTIPLE_CHOICE')).toBe(
        true,
      )
      expect(pack.questions.some((q) => q.type === 'SHORT_ANSWER')).toBe(true)
    }
  })
})
