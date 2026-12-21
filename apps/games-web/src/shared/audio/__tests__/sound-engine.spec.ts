// @vitest-environment happy-dom
import { beforeEach, describe, expect, it } from 'vitest'
import { createSoundEngine } from '../sound-engine'

describe('createSoundEngine', () => {
  beforeEach(() => {
    window.localStorage.clear()
  })

  it('persists mute toggle in storage and does not throw when AudioContext is unavailable', () => {
    const engine = createSoundEngine(window.localStorage)
    expect(engine.isMuted()).toBe(false)
    expect(() => engine.play('correct')).not.toThrow()
    expect(engine.toggleMute()).toBe(true)
    const engineReloaded = createSoundEngine(window.localStorage)
    expect(engineReloaded.isMuted()).toBe(true)
    expect(() => engineReloaded.play('bomb')).not.toThrow()
  })

  it('degrades silently when AudioContext constructor throws or localStorage getter throws SecurityError', () => {
    const originalAudio = globalThis.AudioContext
    const originalDescriptor = Object.getOwnPropertyDescriptor(
      window,
      'localStorage',
    )
    try {
      Object.defineProperty(globalThis, 'AudioContext', {
        configurable: true,
        value: function ThrowingAudioContext() {
          throw new Error('blocked')
        },
      })
      Object.defineProperty(window, 'localStorage', {
        configurable: true,
        get() {
          throw new DOMException('blocked', 'SecurityError')
        },
      })
      const engine = createSoundEngine()
      expect(engine.isMuted()).toBe(false)
      expect(() => engine.play('open')).not.toThrow()
      expect(() => engine.toggleMute()).not.toThrow()
    } finally {
      Object.defineProperty(globalThis, 'AudioContext', {
        configurable: true,
        value: originalAudio,
      })
      if (originalDescriptor) {
        Object.defineProperty(window, 'localStorage', originalDescriptor)
      }
    }
  })
})
