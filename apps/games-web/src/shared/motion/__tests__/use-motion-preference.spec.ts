// @vitest-environment happy-dom
import { beforeEach, describe, expect, it } from 'vitest'
import {
  MOTION_STORAGE_KEY,
  applyMotionAttribute,
  isGameMotionEnabled,
  useMotionPreference,
} from '../useMotionPreference'

describe('useMotionPreference', () => {
  beforeEach(() => {
    window.localStorage.clear()
    delete document.documentElement.dataset.gameMotion
  })

  it('defaults to enabled, toggles DOM data-game-motion attribute, and persists preference', () => {
    const motion = useMotionPreference()
    motion.setMotion(true)
    expect(isGameMotionEnabled()).toBe(true)
    expect(document.documentElement.dataset.gameMotion).toBe('on')

    const next = motion.toggleMotion()
    expect(next).toBe(false)
    expect(document.documentElement.dataset.gameMotion).toBe('off')
    expect(window.localStorage.getItem(MOTION_STORAGE_KEY)).toBe('off')

    applyMotionAttribute(true)
    expect(document.documentElement.dataset.gameMotion).toBe('on')
  })
})
