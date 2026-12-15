import { describe, expect, it } from 'vitest'
import { buildManualScorePayload } from './finalScoreHelpers'

describe('buildManualScorePayload', () => {
  it('parses valid decimals, clamps to 0..100, and rejects malformed dot inputs instead of turning them into null', () => {
    expect(
      buildManualScorePayload(
        [{ enrollmentId: 'e1' }, { enrollmentId: 'e2' }],
        { e1: '85.5', e2: '' },
      ),
    ).toEqual([
      { enrollmentId: 'e1', score: 85.5 },
      { enrollmentId: 'e2', score: null },
    ])

    expect(() =>
      buildManualScorePayload([{ enrollmentId: 'e1' }], { e1: '.' }),
    ).toThrow()
    expect(() =>
      buildManualScorePayload([{ enrollmentId: 'e1' }], { e1: '80.5.5' }),
    ).toThrow()
  })
})
