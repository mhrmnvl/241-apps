// @vitest-environment happy-dom
import { beforeEach, describe, expect, it } from 'vitest'
import { createSeedPacks } from '@/features/question-bank/domain/seed-packs'
import { createMysteryBoxSession } from '../engine'
import {
  SESSION_STORAGE_KEY,
  clearMysteryBoxSession,
  loadMysteryBoxSession,
  saveMysteryBoxSession,
} from '../session-storage'

describe('mystery-box session storage', () => {
  beforeEach(() => {
    window.sessionStorage.clear()
  })

  it('saves, restores, clears valid session and safely returns null on corrupted JSON', () => {
    const pack = createSeedPacks()[0]
    expect(pack).toBeDefined()
    if (!pack) return
    const session = createMysteryBoxSession(pack, {
      packId: pack.id,
      packTitle: pack.title,
      teams: ['Tim A', 'Tim B'],
      questionLimit: 4,
      shuffleBoxes: false,
      enableSurprises: true,
      basePoints: 100,
      timerSeconds: 30,
    })
    saveMysteryBoxSession(session, window.sessionStorage)
    expect(loadMysteryBoxSession(window.sessionStorage)?.config.packId).toBe(
      pack.id,
    )

    clearMysteryBoxSession(window.sessionStorage)
    expect(loadMysteryBoxSession(window.sessionStorage)).toBeNull()

    window.sessionStorage.setItem(SESSION_STORAGE_KEY, '{corrupt')
    expect(loadMysteryBoxSession(window.sessionStorage)).toBeNull()
  })

  it('degrades safely when window.sessionStorage getter throws SecurityError', () => {
    const original = Object.getOwnPropertyDescriptor(window, 'sessionStorage')
    try {
      Object.defineProperty(window, 'sessionStorage', {
        configurable: true,
        get() {
          throw new DOMException('blocked', 'SecurityError')
        },
      })
      expect(loadMysteryBoxSession()).toBeNull()
      expect(() => clearMysteryBoxSession()).not.toThrow()
    } finally {
      if (original) Object.defineProperty(window, 'sessionStorage', original)
    }
  })
})
