import { describe, expect, it } from 'vitest'
import { voidNote } from './statusBadge'

describe('voidNote', () => {
  it('gives the reason, the person and the time', () => {
    expect(
      voidNote({
        voidReason: 'Salah nominal',
        voidedByName: 'Dedi',
        voidedAt: '2026-12-25T07:30:00Z',
      }),
    ).toBe('Salah nominal · Dibatalkan oleh Dedi, 25 Des 2026, 14.30')
  })

  it('leaves out what an old row does not know', () => {
    expect(voidNote({ voidReason: 'Salah nominal' })).toBe('Salah nominal')
    expect(voidNote({ voidReason: null })).toBe('')
  })
})
